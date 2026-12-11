// Package ytm talks to YouTube Music's InnerTube API (the same JSON API the
// music.youtube.com website uses).
package ytm

import (
	"bytes"
	"context"
	"crypto/sha1"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strconv"
	"strings"
	"time"
)

const (
	origin        = "https://music.youtube.com"
	apiBase       = origin + "/youtubei/v1/"
	clientName    = "WEB_REMIX"
	clientVersion = "1.20241127.01.00"
	userAgent     = "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0"
)

// Client is a YouTube Music API client. The zero value is not usable; use New.
type Client struct {
	http   *http.Client
	cookie string // raw Cookie header copied from a signed-in browser (optional)
	lang   string
}

func New(cookie string) *Client {
	return &Client{
		http:   &http.Client{Timeout: 20 * time.Second},
		cookie: strings.TrimSpace(cookie),
		lang:   "en",
	}
}

// SignedIn reports whether a cookie with SAPISID was provided.
func (c *Client) SignedIn() bool { return c.sapisid() != "" }

func (c *Client) sapisid() string {
	for _, part := range strings.Split(c.cookie, ";") {
		k, v, ok := strings.Cut(strings.TrimSpace(part), "=")
		if !ok {
			continue
		}
		if k == "__Secure-3PAPISID" || k == "SAPISID" {
			return v
		}
	}
	return ""
}

// authHeader builds the SAPISIDHASH Authorization header YouTube expects for
// cookie-authenticated requests.
func (c *Client) authHeader() string {
	sid := c.sapisid()
	if sid == "" {
		return ""
	}
	ts := strconv.FormatInt(time.Now().Unix(), 10)
	sum := sha1.Sum([]byte(ts + " " + sid + " " + origin))
	return "SAPISIDHASH " + ts + "_" + hex.EncodeToString(sum[:])
}

func (c *Client) call(ctx context.Context, endpoint string, body map[string]any) (any, error) {
	body["context"] = map[string]any{
		"client": map[string]any{
			"clientName":    clientName,
			"clientVersion": clientVersion,
			"hl":            c.lang,
		},
		"user": map[string]any{},
	}
	buf, err := json.Marshal(body)
	if err != nil {
		return nil, err
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost,
		apiBase+endpoint+"?prettyPrint=false", bytes.NewReader(buf))
	if err != nil {
		return nil, err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("User-Agent", userAgent)
	req.Header.Set("Origin", origin)
	req.Header.Set("X-Origin", origin)
	req.Header.Set("Referer", origin+"/")
	if c.cookie != "" {
		req.Header.Set("Cookie", c.cookie)
		if a := c.authHeader(); a != "" {
			req.Header.Set("Authorization", a)
			req.Header.Set("X-Goog-AuthUser", "0")
		}
	}
	resp, err := c.http.Do(req)
	if err != nil {
		return nil, err
	}
	defer resp.Body.Close()
	data, err := io.ReadAll(resp.Body)
	if err != nil {
		return nil, err
	}
	if resp.StatusCode != http.StatusOK {
		msg := string(data)
		if len(msg) > 300 {
			msg = msg[:300]
		}
		return nil, fmt.Errorf("ytm %s: HTTP %d: %s", endpoint, resp.StatusCode, msg)
	}
	var out any
	if err := json.Unmarshal(data, &out); err != nil {
		return nil, err
	}
	return out, nil
}

// Filter selects which kind of result a search returns.
type Filter int

const (
	FilterSongs Filter = iota
	FilterVideos
	FilterAlbums
	FilterArtists
	FilterPlaylists
)

func (f Filter) String() string {
	return [...]string{"Songs", "Videos", "Albums", "Artists", "Playlists"}[f]
}

// Search params as used by the website's filter chips.
var filterParams = map[Filter]string{
	FilterSongs:     "EgWKAQIIAWoKEAkQBRAKEAMQBA==",
	FilterVideos:    "EgWKAQIQAWoKEAkQChAFEAMQBA==",
	FilterAlbums:    "EgWKAQIYAWoKEAkQChAFEAMQBA==",
	FilterArtists:   "EgWKAQIgAWoKEAkQChAFEAMQBA==",
	FilterPlaylists: "EgeKAQQoAEABagoQAxAEEAoQCRAF",
}

// Search runs a filtered search.
func (c *Client) Search(ctx context.Context, query string, f Filter) ([]Item, error) {
	root, err := c.call(ctx, "search", map[string]any{
		"query":  query,
		"params": filterParams[f],
	})
	if err != nil {
		return nil, err
	}
	return parseListItems(root), nil
}

// Browse opens an album, playlist or artist page and returns its songs
// (for artists: the "Top songs" shelf) plus the page title.
func (c *Client) Browse(ctx context.Context, browseID string) (string, []Item, error) {
	root, err := c.call(ctx, "browse", map[string]any{"browseId": browseID})
	if err != nil {
		return "", nil, err
	}
	title, artist, thumb := pageHeader(root)
	all := parseListItems(root)
	items := all[:0]
	for _, it := range all {
		if !it.Playable() {
			continue
		}
		// Album rows usually carry no artist/thumbnail; fill from the header.
		if it.Artists == "" {
			it.Artists = artist
		}
		if it.Thumbnail == "" {
			it.Thumbnail = thumb
			if strings.HasPrefix(browseID, "MPRE") {
				it.Album = title
			}
		}
		items = append(items, it)
	}
	return title, items, nil
}

// Radio returns an autoplay queue ("Up next") seeded by a song.
func (c *Client) Radio(ctx context.Context, videoID string) ([]Item, error) {
	root, err := c.call(ctx, "next", map[string]any{
		"videoId":     videoID,
		"playlistId":  "RDAMVM" + videoID,
		"isAudioOnly": true,
	})
	if err != nil {
		return nil, err
	}
	var out []Item
	walk(root, func(m map[string]any) bool {
		r, ok := m["playlistPanelVideoRenderer"].(map[string]any)
		if !ok {
			return true
		}
		it := Item{Kind: KindSong}
		it.VideoID = str(r, "videoId")
		it.Title = runsText(get(r, "title"))
		byline := runs(get(r, "longBylineText"))
		it.Artists, it.Album = splitByline(byline)
		it.Duration = runsText(get(r, "lengthText"))
		it.Thumbnail = bestThumb(get(r, "thumbnail"))
		if it.VideoID != "" {
			out = append(out, it)
		}
		return false
	})
	return out, nil
}

// LikedSongs returns the signed-in user's liked music (requires cookie).
func (c *Client) LikedSongs(ctx context.Context) ([]Item, error) {
	if !c.SignedIn() {
		return nil, fmt.Errorf("not signed in: paste your music.youtube.com cookie in Settings")
	}
	_, items, err := c.Browse(ctx, "VLLM")
	return items, err
}
