package main

import (
	"image"
	_ "image/jpeg"
	_ "image/png"
	"net/http"
	"regexp"
	"sync"
	"time"

	"gioui.org/op/paint"
	_ "golang.org/x/image/webp"
)

// imageCache downloads thumbnails in the background and keeps them as Gio
// image ops.
type imageCache struct {
	mu         sync.Mutex
	m          map[string]*imgEntry
	sem        chan struct{}
	http       *http.Client
	invalidate func()
}

type imgEntry struct {
	op     paint.ImageOp
	ready  bool
	failed bool
}

func newImageCache(invalidate func()) *imageCache {
	return &imageCache{
		m:          map[string]*imgEntry{},
		sem:        make(chan struct{}, 6),
		http:       &http.Client{Timeout: 15 * time.Second},
		invalidate: invalidate,
	}
}

var lh3Size = regexp.MustCompile(`=w\d+-h\d+`)

// get returns the image if it is loaded; otherwise starts loading it.
func (c *imageCache) get(url string) (paint.ImageOp, bool) {
	if url == "" {
		return paint.ImageOp{}, false
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	if e, ok := c.m[url]; ok {
		return e.op, e.ready
	}
	e := &imgEntry{}
	c.m[url] = e
	go c.fetch(url, e)
	return paint.ImageOp{}, false
}

func (c *imageCache) fetch(url string, e *imgEntry) {
	c.sem <- struct{}{}
	defer func() { <-c.sem }()
	// Google's image CDN can resize: ask for something crisp but small.
	src := lh3Size.ReplaceAllString(url, "=w240-h240")
	resp, err := c.http.Get(src)
	if err != nil {
		c.fail(e)
		return
	}
	defer resp.Body.Close()
	img, _, err := image.Decode(resp.Body)
	if err != nil {
		c.fail(e)
		return
	}
	op := paint.NewImageOp(img)
	op.Filter = paint.FilterLinear
	c.mu.Lock()
	e.op, e.ready = op, true
	c.mu.Unlock()
	c.invalidate()
}

func (c *imageCache) fail(e *imgEntry) {
	c.mu.Lock()
	e.failed = true
	c.mu.Unlock()
}
