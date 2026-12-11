package ytm

import (
	"html"
	"regexp"
	"strings"
)

type Kind int

const (
	KindSong Kind = iota
	KindVideo
	KindAlbum
	KindArtist
	KindPlaylist
)

// Item is one row in a result list: something playable (song/video) or
// something openable (album/artist/playlist).
type Item struct {
	Kind      Kind
	Title     string
	Artists   string
	Album     string
	Duration  string // "3:12"
	Subtitle  string // raw second line for non-song rows
	Thumbnail string
	VideoID   string // set for playable rows
	BrowseID  string // set for openable rows
}

func (it Item) Playable() bool { return it.VideoID != "" }

// ---- generic JSON helpers -------------------------------------------------

// get follows a path of map keys / slice indexes (int) through decoded JSON.
func get(v any, path ...any) any {
	for _, p := range path {
		switch k := p.(type) {
		case string:
			m, ok := v.(map[string]any)
			if !ok {
				return nil
			}
			v = m[k]
		case int:
			s, ok := v.([]any)
			if !ok || k < 0 || k >= len(s) {
				return nil
			}
			v = s[k]
		}
	}
	return v
}

func str(v any, path ...any) string {
	s, _ := get(v, path...).(string)
	return s
}

// walk visits every JSON object depth-first. If fn returns false the
// object's children are skipped.
func walk(v any, fn func(map[string]any) bool) {
	switch t := v.(type) {
	case map[string]any:
		if !fn(t) {
			return
		}
		for _, c := range t {
			walk(c, fn)
		}
	case []any:
		for _, c := range t {
			walk(c, fn)
		}
	}
}

type run struct {
	Text     string
	PageType string
	BrowseID string
}

func runs(v any) []run {
	rs, _ := get(v, "runs").([]any)
	out := make([]run, 0, len(rs))
	for _, r := range rs {
		out = append(out, run{
			Text:     html.UnescapeString(str(r, "text")),
			PageType: str(r, "navigationEndpoint", "browseEndpoint", "browseEndpointContextSupportedConfigs", "browseEndpointContextMusicConfig", "pageType"),
			BrowseID: str(r, "navigationEndpoint", "browseEndpoint", "browseId"),
		})
	}
	return out
}

func runsText(v any) string {
	if s := str(v, "simpleText"); s != "" {
		return html.UnescapeString(s)
	}
	var b strings.Builder
	for _, r := range runs(v) {
		b.WriteString(r.Text)
	}
	return b.String()
}

func bestThumb(v any) string {
	var url string
	walk(v, func(m map[string]any) bool {
		if ts, ok := m["thumbnails"].([]any); ok && len(ts) > 0 {
			url = str(ts[len(ts)-1], "url")
			return false
		}
		return url == ""
	})
	return url
}

var durRe = regexp.MustCompile(`^\d+(:\d{2}){1,2}$`)

// splitByline turns "Artist • Album • 3:12" style runs into artists + album.
func splitByline(rs []run) (artists, album string) {
	var arts []string
	var plain []string
	for _, r := range rs {
		t := strings.TrimSpace(r.Text)
		if t == "" || t == "•" || t == "&" || t == "," {
			continue
		}
		switch r.PageType {
		case "MUSIC_PAGE_TYPE_ARTIST", "MUSIC_PAGE_TYPE_USER_CHANNEL":
			arts = append(arts, t)
		case "MUSIC_PAGE_TYPE_ALBUM":
			album = t
		default:
			plain = append(plain, t)
		}
	}
	if len(arts) == 0 && len(plain) > 0 {
		// Unlinked artist name: first plain token that is not a type label,
		// view count or duration.
		for _, p := range plain {
			if durRe.MatchString(p) || isLabel(p) || strings.Contains(p, "views") || strings.Contains(p, "plays") {
				continue
			}
			arts = append(arts, p)
			break
		}
	}
	return strings.Join(arts, ", "), album
}

func isLabel(s string) bool {
	switch s {
	case "Song", "Video", "Album", "Single", "EP", "Artist", "Playlist", "Episode", "Podcast":
		return true
	}
	return false
}

// ---- list parsing -----------------------------------------------------------

func parseListItems(root any) []Item {
	var out []Item
	walk(root, func(m map[string]any) bool {
		r, ok := m["musicResponsiveListItemRenderer"].(map[string]any)
		if !ok {
			return true
		}
		if it, ok := parseListItem(r); ok {
			out = append(out, it)
		}
		return false
	})
	return out
}

func parseListItem(r map[string]any) (Item, bool) {
	cols, _ := r["flexColumns"].([]any)
	col := func(i int) any {
		return get(cols, i, "musicResponsiveListItemFlexColumnRenderer", "text")
	}
	var it Item
	it.Title = runsText(col(0))
	if it.Title == "" {
		return it, false
	}
	var second []run
	for i := 1; i < len(cols); i++ {
		second = append(second, runs(col(i))...)
	}
	it.Thumbnail = bestThumb(get(r, "thumbnail"))
	it.Duration = runsText(get(r, "fixedColumns", 0, "musicResponsiveListItemFixedColumnRenderer", "text"))
	for _, s := range second {
		if t := strings.TrimSpace(s.Text); it.Duration == "" && durRe.MatchString(t) {
			it.Duration = t
		}
	}

	it.VideoID = str(r, "playlistItemData", "videoId")
	if it.VideoID == "" {
		it.VideoID = str(r, "overlay", "musicItemThumbnailOverlayRenderer", "content",
			"musicPlayButtonRenderer", "playNavigationEndpoint", "watchEndpoint", "videoId")
	}
	pageType := str(r, "navigationEndpoint", "browseEndpoint", "browseEndpointContextSupportedConfigs",
		"browseEndpointContextMusicConfig", "pageType")
	it.BrowseID = str(r, "navigationEndpoint", "browseEndpoint", "browseId")

	var parts []string
	for _, s := range second {
		if t := strings.TrimSpace(s.Text); t != "" && t != "•" {
			parts = append(parts, t)
		}
	}
	it.Subtitle = strings.Join(parts, " • ")

	switch {
	case it.BrowseID != "" && pageType == "MUSIC_PAGE_TYPE_ARTIST":
		it.Kind = KindArtist
		it.VideoID = ""
	case it.BrowseID != "" && pageType == "MUSIC_PAGE_TYPE_ALBUM":
		it.Kind = KindAlbum
		it.VideoID = ""
		it.Artists, _ = splitByline(second)
	case it.BrowseID != "" && pageType == "MUSIC_PAGE_TYPE_PLAYLIST":
		it.Kind = KindPlaylist
		it.VideoID = ""
	case it.VideoID != "":
		it.Kind = KindSong
		mvt := str(r, "overlay", "musicItemThumbnailOverlayRenderer", "content", "musicPlayButtonRenderer",
			"playNavigationEndpoint", "watchEndpoint", "watchEndpointMusicSupportedConfigs",
			"watchEndpointMusicConfig", "musicVideoType")
		if mvt == "MUSIC_VIDEO_TYPE_UGC" || mvt == "MUSIC_VIDEO_TYPE_OMV" {
			it.Kind = KindVideo
		}
		it.Artists, it.Album = splitByline(second)
	default:
		return it, false
	}
	return it, true
}

// pageHeader returns title, subtitle (artist) and thumbnail of a browse page.
func pageHeader(root any) (title, artist, thumb string) {
	for _, key := range []string{
		"musicResponsiveHeaderRenderer", "musicImmersiveHeaderRenderer",
		"musicVisualHeaderRenderer", "musicDetailHeaderRenderer", "musicEditablePlaylistDetailHeaderRenderer",
	} {
		var h map[string]any
		walk(root, func(m map[string]any) bool {
			if h != nil {
				return false
			}
			if x, ok := m[key].(map[string]any); ok {
				h = x
				return false
			}
			return true
		})
		if h == nil {
			continue
		}
		title = runsText(h["title"])
		if title == "" {
			continue
		}
		artist = runsText(h["straplineTextOne"])
		if artist == "" {
			a, _ := splitByline(runs(h["subtitle"]))
			artist = a
		}
		thumb = bestThumb(h["thumbnail"])
		return
	}
	return
}

func pageTitle(root any) string {
	t, _, _ := pageHeader(root)
	return t
}
