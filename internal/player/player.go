// Package player plays YouTube Music tracks: yt-dlp resolves the stream URL,
// ffmpeg decodes it to PCM and oto sends it to the sound card.
package player

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os/exec"
	"strings"
	"sync"
	"time"

	"github.com/ebitengine/oto/v3"

	"cobham-music/internal/ytm"
)

const (
	sampleRate  = 48000
	channels    = 2
	bytesPerSec = sampleRate * channels * 2 // s16le
)

// State is a snapshot of the player for the UI.
type State struct {
	Queue    []ytm.Item
	Index    int // -1 when nothing is selected
	Playing  bool
	Loading  bool
	Pos, Dur time.Duration
	Volume   float64
	Autoplay bool
	Err      string
}

func (s State) Current() (ytm.Item, bool) {
	if s.Index < 0 || s.Index >= len(s.Queue) {
		return ytm.Item{}, false
	}
	return s.Queue[s.Index], true
}

type stream struct {
	url     string
	headers map[string]string
	dur     time.Duration
	fetched time.Time
}

type Player struct {
	api      *ytm.Client
	onChange func()

	mu       sync.Mutex
	otoCtx   *oto.Context
	out      *oto.Player
	src      *pcmSource
	queue    []ytm.Item
	index    int
	paused   bool
	loading  bool
	start    time.Duration // seek offset of the current ffmpeg process
	dur      time.Duration
	volume   float64
	autoplay bool
	err      string
	gen      int // bumped on every load; stale loads are discarded
	streams  map[string]stream
	radioing bool
}

// New opens the audio device. onChange is called (from any goroutine)
// whenever the state changes so the UI can redraw.
func New(api *ytm.Client, onChange func()) (*Player, error) {
	ctx, ready, err := oto.NewContext(&oto.NewContextOptions{
		SampleRate:   sampleRate,
		ChannelCount: channels,
		Format:       oto.FormatSignedInt16LE,
		BufferSize:   100 * time.Millisecond,
	})
	if err != nil {
		return nil, fmt.Errorf("audio device: %w", err)
	}
	<-ready
	p := &Player{
		api: api, onChange: onChange, otoCtx: ctx,
		index: -1, volume: 0.8, autoplay: true,
		streams: map[string]stream{},
	}
	go p.monitor()
	return p, nil
}

func (p *Player) SetAPI(api *ytm.Client) {
	p.mu.Lock()
	p.api = api
	p.mu.Unlock()
}

func (p *Player) changed() {
	if p.onChange != nil {
		p.onChange()
	}
}

// State returns a snapshot.
func (p *Player) State() State {
	p.mu.Lock()
	defer p.mu.Unlock()
	return State{
		Queue:    append([]ytm.Item(nil), p.queue...),
		Index:    p.index,
		Playing:  p.out != nil && !p.paused,
		Loading:  p.loading,
		Pos:      p.posLocked(),
		Dur:      p.dur,
		Volume:   p.volume,
		Autoplay: p.autoplay,
		Err:      p.err,
	}
}

func (p *Player) posLocked() time.Duration {
	if p.src == nil {
		return p.start
	}
	played := p.src.read() - int64(p.out.BufferedSize())
	if played < 0 {
		played = 0
	}
	pos := p.start + time.Duration(played)*time.Second/bytesPerSec
	if p.dur > 0 && pos > p.dur {
		pos = p.dur
	}
	return pos
}

// ---- queue ----------------------------------------------------------------

// PlayList replaces the queue with items and starts playing items[i].
func (p *Player) PlayList(items []ytm.Item, i int) {
	p.mu.Lock()
	p.queue = playable(items)
	// Map i (index in items) to index in the filtered queue.
	idx := 0
	for j := 0; j < i && j < len(items); j++ {
		if items[j].Playable() {
			idx++
		}
	}
	if idx >= len(p.queue) {
		idx = len(p.queue) - 1
	}
	p.index = idx
	p.mu.Unlock()
	p.load(0)
}

// Enqueue appends to the end of the queue (starts playing if idle).
func (p *Player) Enqueue(items ...ytm.Item) {
	p.mu.Lock()
	idle := p.index < 0 || p.index >= len(p.queue)
	p.queue = append(p.queue, playable(items)...)
	if idle && len(p.queue) > 0 {
		if p.index < 0 {
			p.index = 0
		}
		p.mu.Unlock()
		p.load(0)
		return
	}
	p.mu.Unlock()
	p.changed()
}

// PlayNext inserts after the current track.
func (p *Player) PlayNext(it ytm.Item) {
	if !it.Playable() {
		return
	}
	p.mu.Lock()
	if p.index < 0 {
		p.mu.Unlock()
		p.Enqueue(it)
		return
	}
	at := p.index + 1
	p.queue = append(p.queue[:at], append([]ytm.Item{it}, p.queue[at:]...)...)
	p.mu.Unlock()
	p.changed()
}

func (p *Player) Remove(i int) {
	p.mu.Lock()
	if i < 0 || i >= len(p.queue) {
		p.mu.Unlock()
		return
	}
	p.queue = append(p.queue[:i], p.queue[i+1:]...)
	switch {
	case i < p.index:
		p.index--
	case i == p.index:
		p.mu.Unlock()
		if p.index < len(p.queue) {
			p.load(0)
		} else {
			p.Stop()
		}
		return
	}
	p.mu.Unlock()
	p.changed()
}

func (p *Player) ClearQueue() {
	p.Stop()
	p.mu.Lock()
	p.queue = nil
	p.index = -1
	p.mu.Unlock()
	p.changed()
}

func (p *Player) Jump(i int) {
	p.mu.Lock()
	if i < 0 || i >= len(p.queue) {
		p.mu.Unlock()
		return
	}
	p.index = i
	p.mu.Unlock()
	p.load(0)
}

func (p *Player) Next() {
	p.mu.Lock()
	if p.index+1 < len(p.queue) {
		p.index++
		p.mu.Unlock()
		p.load(0)
		return
	}
	auto := p.autoplay
	p.mu.Unlock()
	if auto && p.extendWithRadio() {
		p.Next()
		return
	}
	p.Stop()
}

func (p *Player) Prev() {
	p.mu.Lock()
	if p.posLocked() > 3*time.Second || p.index <= 0 {
		p.mu.Unlock()
		p.Seek(0)
		return
	}
	p.index--
	p.mu.Unlock()
	p.load(0)
}

func (p *Player) SetAutoplay(on bool) {
	p.mu.Lock()
	p.autoplay = on
	p.mu.Unlock()
	p.changed()
}

// extendWithRadio appends YouTube's "Up next" for the last track.
func (p *Player) extendWithRadio() bool {
	p.mu.Lock()
	if p.radioing || len(p.queue) == 0 {
		p.mu.Unlock()
		return false
	}
	p.radioing = true
	seed := p.queue[len(p.queue)-1].VideoID
	api := p.api
	p.mu.Unlock()
	defer func() { p.mu.Lock(); p.radioing = false; p.mu.Unlock() }()

	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	items, err := api.Radio(ctx, seed)
	if err != nil {
		p.setErr("autoplay: " + err.Error())
		return false
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	seen := map[string]bool{}
	for _, q := range p.queue {
		seen[q.VideoID] = true
	}
	added := 0
	for _, it := range items {
		if !seen[it.VideoID] {
			p.queue = append(p.queue, it)
			seen[it.VideoID] = true
			added++
		}
	}
	return added > 0
}

// ---- transport --------------------------------------------------------------

func (p *Player) TogglePause() {
	p.mu.Lock()
	if p.out == nil {
		has := p.index >= 0 && p.index < len(p.queue)
		p.mu.Unlock()
		if has {
			p.load(0)
		}
		return
	}
	if p.paused {
		p.out.Play()
	} else {
		p.out.Pause()
	}
	p.paused = !p.paused
	p.mu.Unlock()
	p.changed()
}

func (p *Player) SetVolume(v float64) {
	v = max(0, min(1, v))
	p.mu.Lock()
	p.volume = v
	if p.out != nil {
		p.out.SetVolume(v * v) // perceptual curve
	}
	p.mu.Unlock()
	p.changed()
}

func (p *Player) Seek(pos time.Duration) {
	p.mu.Lock()
	if p.index < 0 || p.index >= len(p.queue) {
		p.mu.Unlock()
		return
	}
	if p.dur > 0 && pos > p.dur-time.Second {
		pos = p.dur - time.Second
	}
	p.mu.Unlock()
	p.load(max(0, pos))
}

// Stop halts playback but keeps the queue.
func (p *Player) Stop() {
	p.mu.Lock()
	p.gen++
	p.stopLocked()
	p.start = 0
	p.loading = false
	p.mu.Unlock()
	p.changed()
}

func (p *Player) stopLocked() {
	if p.out != nil {
		p.out.Pause()
		_ = p.out.Close()
		p.out = nil
	}
	if p.src != nil {
		p.src.close()
		p.src = nil
	}
	p.paused = false
}

func (p *Player) setErr(msg string) {
	p.mu.Lock()
	p.err = msg
	p.mu.Unlock()
	p.changed()
}

// load (re)starts the current track at pos.
func (p *Player) load(pos time.Duration) {
	p.mu.Lock()
	if p.index < 0 || p.index >= len(p.queue) {
		p.mu.Unlock()
		return
	}
	p.gen++
	gen := p.gen
	track := p.queue[p.index]
	keepPaused := p.paused && pos > 0
	p.stopLocked()
	p.loading = true
	p.err = ""
	p.start = pos
	if pos == 0 {
		p.dur = 0
	}
	cached, ok := p.streams[track.VideoID]
	p.mu.Unlock()
	p.changed()

	go func() {
		st := cached
		if !ok || time.Since(st.fetched) > 3*time.Hour {
			var err error
			st, err = resolve(track.VideoID)
			if err != nil {
				p.mu.Lock()
				if gen == p.gen {
					p.loading = false
					p.err = err.Error()
				}
				p.mu.Unlock()
				p.changed()
				return
			}
			p.mu.Lock()
			p.streams[track.VideoID] = st
			p.mu.Unlock()
		}
		src, err := startFFmpeg(st, pos)
		p.mu.Lock()
		if gen != p.gen { // superseded while we were resolving
			p.mu.Unlock()
			if src != nil {
				src.close()
			}
			return
		}
		p.loading = false
		if err != nil {
			p.err = err.Error()
			p.mu.Unlock()
			p.changed()
			return
		}
		p.src = src
		p.dur = st.dur
		p.out = p.otoCtx.NewPlayer(src)
		p.out.SetBufferSize(bytesPerSec / 2)
		p.out.SetVolume(p.volume * p.volume)
		if keepPaused {
			p.paused = true
		} else {
			p.out.Play()
		}
		p.mu.Unlock()
		p.changed()
	}()
}

// monitor advances to the next track when the current one ends and ticks
// the UI so the seek bar moves.
func (p *Player) monitor() {
	t := time.NewTicker(250 * time.Millisecond)
	for range t.C {
		p.mu.Lock()
		active := p.out != nil && !p.paused
		ended := active && p.src.done() && !p.out.IsPlaying()
		var ffErr error
		if ended {
			ffErr = p.src.failure()
			p.stopLocked() // so the next tick doesn't fire again
		}
		p.mu.Unlock()
		if ended {
			if ffErr != nil {
				p.setErr(ffErr.Error())
				p.Stop()
				continue
			}
			go p.Next()
			continue
		}
		if active {
			p.changed()
		}
	}
}

func playable(items []ytm.Item) []ytm.Item {
	out := make([]ytm.Item, 0, len(items))
	for _, it := range items {
		if it.Playable() {
			out = append(out, it)
		}
	}
	return out
}

// ---- yt-dlp / ffmpeg -------------------------------------------------------

// ExtraYtdlpArgs lets the app pass e.g. --cookies-from-browser firefox.
var ExtraYtdlpArgs []string

func resolve(videoID string) (stream, error) {
	args := []string{"-f", "bestaudio", "-j", "--no-playlist", "--no-warnings"}
	if _, err := exec.LookPath("deno"); err != nil {
		if node, err := exec.LookPath("node"); err == nil {
			args = append(args, "--js-runtimes", "node:"+node)
		}
	}
	args = append(args, ExtraYtdlpArgs...)
	args = append(args, "https://music.youtube.com/watch?v="+videoID)
	cmd := exec.Command("yt-dlp", args...)
	var stderr strings.Builder
	cmd.Stderr = &stderr
	out, err := cmd.Output()
	if err != nil {
		msg := strings.TrimSpace(stderr.String())
		if i := strings.LastIndex(msg, "\n"); i >= 0 {
			msg = msg[i+1:]
		}
		if errors.Is(err, exec.ErrNotFound) {
			msg = "yt-dlp is not installed"
		}
		return stream{}, fmt.Errorf("yt-dlp: %s", msg)
	}
	var info struct {
		URL      string            `json:"url"`
		Duration float64           `json:"duration"`
		Headers  map[string]string `json:"http_headers"`
	}
	if err := json.Unmarshal(out, &info); err != nil {
		return stream{}, fmt.Errorf("yt-dlp output: %w", err)
	}
	if info.URL == "" {
		return stream{}, errors.New("yt-dlp: no audio URL")
	}
	return stream{
		url: info.URL, headers: info.Headers, fetched: time.Now(),
		dur: time.Duration(info.Duration * float64(time.Second)),
	}, nil
}

func startFFmpeg(st stream, pos time.Duration) (*pcmSource, error) {
	args := []string{"-hide_banner", "-loglevel", "error", "-nostdin",
		"-reconnect", "1", "-reconnect_streamed", "1", "-reconnect_delay_max", "5"}
	var hdr strings.Builder
	for k, v := range st.headers {
		if strings.EqualFold(k, "User-Agent") {
			args = append(args, "-user_agent", v)
			continue
		}
		fmt.Fprintf(&hdr, "%s: %s\r\n", k, v)
	}
	if hdr.Len() > 0 {
		args = append(args, "-headers", hdr.String())
	}
	if pos > 0 {
		args = append(args, "-ss", fmt.Sprintf("%.3f", pos.Seconds()))
	}
	args = append(args, "-i", st.url, "-vn", "-f", "s16le",
		"-ac", fmt.Sprint(channels), "-ar", fmt.Sprint(sampleRate), "pipe:1")
	cmd := exec.Command("ffmpeg", args...)
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		return nil, err
	}
	var stderr strings.Builder
	cmd.Stderr = &stderr
	if err := cmd.Start(); err != nil {
		if errors.Is(err, exec.ErrNotFound) {
			return nil, errors.New("ffmpeg is not installed")
		}
		return nil, err
	}
	return &pcmSource{cmd: cmd, r: stdout, stderr: &stderr}, nil
}

// pcmSource is ffmpeg's stdout, counting bytes for the position display.
type pcmSource struct {
	cmd    *exec.Cmd
	r      io.ReadCloser
	stderr *strings.Builder

	waitOnce sync.Once
	waitErr  error

	mu     sync.Mutex
	n      int64
	eof    bool
	err    error
	closed bool
}

func (s *pcmSource) Read(b []byte) (int, error) {
	if s.done() {
		return 0, io.EOF
	}
	n, err := s.r.Read(b)
	s.mu.Lock()
	s.n += int64(n)
	if err != nil {
		s.eof = true
		if !s.closed && !errors.Is(err, io.EOF) {
			s.err = err
		}
	}
	s.mu.Unlock()
	if err != nil {
		if werr := s.wait(); werr != nil {
			s.mu.Lock()
			if !s.closed && s.err == nil {
				msg := strings.TrimSpace(s.stderr.String())
				if msg == "" {
					msg = werr.Error()
				}
				s.err = fmt.Errorf("ffmpeg: %s", msg)
			}
			s.mu.Unlock()
		}
		return n, io.EOF
	}
	return n, nil
}

func (s *pcmSource) wait() error {
	s.waitOnce.Do(func() { s.waitErr = s.cmd.Wait() })
	return s.waitErr
}

func (s *pcmSource) read() int64 { s.mu.Lock(); defer s.mu.Unlock(); return s.n }
func (s *pcmSource) done() bool  { s.mu.Lock(); defer s.mu.Unlock(); return s.eof }
func (s *pcmSource) failure() error {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.err
}

func (s *pcmSource) close() {
	s.mu.Lock()
	s.closed = true
	s.mu.Unlock()
	if s.cmd.Process != nil {
		_ = s.cmd.Process.Kill()
	}
	go s.wait() // reap the process
}
