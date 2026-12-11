// Cobham Music: a lightweight native YouTube Music client written in Go with Gio.
package main

import (
	"context"
	"fmt"
	"image"
	"image/color"
	"log"
	"os"
	"strings"
	"sync"
	"time"

	"gioui.org/app"
	"gioui.org/font"
	"gioui.org/layout"
	"gioui.org/op"
	"gioui.org/op/clip"
	"gioui.org/op/paint"
	"gioui.org/unit"
	"gioui.org/widget"
	"gioui.org/widget/material"
	"golang.org/x/exp/shiny/materialdesign/icons"

	"cobham-music/internal/player"
	"cobham-music/internal/ytm"
)

type (
	C = layout.Context
	D = layout.Dimensions
)

var (
	colBg      = color.NRGBA{R: 0x0f, G: 0x0f, B: 0x0f, A: 0xff}
	colSide    = color.NRGBA{R: 0x18, G: 0x18, B: 0x18, A: 0xff}
	colBar     = color.NRGBA{R: 0x21, G: 0x21, B: 0x21, A: 0xff}
	colHover   = color.NRGBA{R: 0xff, G: 0xff, B: 0xff, A: 0x12}
	colActive  = color.NRGBA{R: 0xff, G: 0xff, B: 0xff, A: 0x22}
	colText    = color.NRGBA{R: 0xff, G: 0xff, B: 0xff, A: 0xff}
	colDim     = color.NRGBA{R: 0xaa, G: 0xaa, B: 0xaa, A: 0xff}
	colAccent  = color.NRGBA{R: 0xff, G: 0x00, B: 0x33, A: 0xff}
	colError   = color.NRGBA{R: 0xff, G: 0x6b, B: 0x6b, A: 0xff}
	colPlaceho = color.NRGBA{R: 0x33, G: 0x33, B: 0x33, A: 0xff}
)

func mustIcon(data []byte) *widget.Icon {
	ic, err := widget.NewIcon(data)
	if err != nil {
		panic(err)
	}
	return ic
}

var (
	icPlay     = mustIcon(icons.AVPlayArrow)
	icPause    = mustIcon(icons.AVPause)
	icNext     = mustIcon(icons.AVSkipNext)
	icPrev     = mustIcon(icons.AVSkipPrevious)
	icAddQueue = mustIcon(icons.AVPlaylistAdd)
	icPlayNext = mustIcon(icons.AVQueuePlayNext)
	icRemove   = mustIcon(icons.ContentClear)
	icBack     = mustIcon(icons.NavigationArrowBack)
	icSearch   = mustIcon(icons.ActionSearch)
	icLiked    = mustIcon(icons.ActionThumbUp)
	icQueue    = mustIcon(icons.AVQueueMusic)
	icSettings = mustIcon(icons.ActionSettings)
	icVolume   = mustIcon(icons.AVVolumeUp)
	icChevron  = mustIcon(icons.NavigationChevronRight)
	icPlayAll  = mustIcon(icons.AVPlayCircleFilled)
)

func main() {
	go func() {
		w := new(app.Window)
		w.Option(app.Title("Cobham Music"), app.Size(unit.Dp(1100), unit.Dp(720)),
			app.MinSize(unit.Dp(720), unit.Dp(480)))
		if err := newApp(w).run(); err != nil {
			log.Fatal(err)
		}
		os.Exit(0)
	}()
	app.Main()
}

// ---- app state ------------------------------------------------------------

type page int

const (
	pageSearch page = iota
	pageLiked
	pageQueue
	pageSettings
)

type row struct {
	open, next, add widget.Clickable
}

// resultSet is one list of items shown on a page.
type resultSet struct {
	title   string
	items   []ytm.Item
	loading bool
	err     string
	gen     int
	rows    []row
	list    widget.List
	playAll widget.Clickable
}

func newResultSet() *resultSet {
	rs := &resultSet{}
	rs.list.Axis = layout.Vertical
	return rs
}

type App struct {
	w      *app.Window
	th     *material.Theme
	cfg    Config
	api    *ytm.Client
	player *player.Player
	imgs   *imageCache

	mu sync.Mutex // guards resultSets (written by fetch goroutines)

	page    page
	nav     [4]widget.Clickable
	search  *resultSet
	liked   *resultSet
	browse  []*resultSet // album/artist/playlist pages, last is shown
	back    widget.Clickable
	filter  ytm.Filter
	filters [5]widget.Clickable

	searchEd  widget.Editor
	searchBtn widget.Clickable

	queueList widget.List
	queueRows []row
	clearQ    widget.Clickable

	prev, playPause, next widget.Clickable
	seek                  widget.Float
	seekPending           bool
	volume                widget.Float
	autoplay              widget.Bool

	cookieEd, argsEd widget.Editor
	saveBtn          widget.Clickable
	saveMsg          string

	initErr string
}

func newApp(w *app.Window) *App {
	a := &App{w: w, cfg: loadConfig()}
	a.th = material.NewTheme()
	a.th.Palette = material.Palette{Bg: colBg, Fg: colText, ContrastBg: colAccent, ContrastFg: colText}
	a.th.TextSize = unit.Sp(14)
	a.api = ytm.New(a.cfg.Cookie)
	a.imgs = newImageCache(w.Invalidate)
	a.search, a.liked = newResultSet(), newResultSet()
	a.queueList.Axis = layout.Vertical
	a.searchEd = widget.Editor{SingleLine: true, Submit: true}
	a.cookieEd = widget.Editor{SingleLine: true, Mask: '•'}
	a.cookieEd.SetText(a.cfg.Cookie)
	a.argsEd = widget.Editor{SingleLine: true}
	a.argsEd.SetText(a.cfg.YtdlpArgs)
	player.ExtraYtdlpArgs = a.cfg.ytdlpArgs()

	p, err := player.New(a.api, w.Invalidate)
	if err != nil {
		a.initErr = err.Error()
	} else {
		a.player = p
		p.SetVolume(a.cfg.Volume)
	}
	a.volume.Value = float32(a.cfg.Volume)
	a.autoplay.Value = true
	return a
}

func (a *App) run() error {
	var ops op.Ops
	for {
		switch e := a.w.Event().(type) {
		case app.DestroyEvent:
			if a.player != nil {
				a.player.Stop()
			}
			a.cfg.Volume = float64(a.volume.Value)
			_ = a.cfg.save()
			return e.Err
		case app.FrameEvent:
			gtx := app.NewContext(&ops, e)
			a.layout(gtx)
			e.Frame(gtx.Ops)
		}
	}
}

// fetch runs f in the background and stores the result in rs.
func (a *App) fetch(rs *resultSet, f func(ctx context.Context) (string, []ytm.Item, error)) {
	a.mu.Lock()
	rs.gen++
	gen := rs.gen
	rs.loading, rs.err, rs.items, rs.rows = true, "", nil, nil
	rs.list.Position = layout.Position{}
	a.mu.Unlock()
	go func() {
		ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
		defer cancel()
		title, items, err := f(ctx)
		a.mu.Lock()
		if gen == rs.gen {
			rs.loading = false
			if title != "" {
				rs.title = title
			}
			if err != nil {
				rs.err = err.Error()
			} else {
				rs.items = items
				rs.rows = make([]row, len(items))
			}
		}
		a.mu.Unlock()
		a.w.Invalidate()
	}()
}

func (a *App) doSearch() {
	q := strings.TrimSpace(a.searchEd.Text())
	if q == "" {
		return
	}
	a.page = pageSearch
	a.browse = nil
	api, f := a.api, a.filter
	a.fetch(a.search, func(ctx context.Context) (string, []ytm.Item, error) {
		items, err := api.Search(ctx, q, f)
		return fmt.Sprintf("%s for “%s”", f, q), items, err
	})
}

func (a *App) openBrowse(it ytm.Item) {
	rs := newResultSet()
	rs.title = it.Title
	a.browse = append(a.browse, rs)
	api, id := a.api, it.BrowseID
	a.fetch(rs, func(ctx context.Context) (string, []ytm.Item, error) {
		return api.Browse(ctx, id)
	})
}

func (a *App) loadLiked() {
	api := a.api
	a.fetch(a.liked, func(ctx context.Context) (string, []ytm.Item, error) {
		items, err := api.LikedSongs(ctx)
		return "Liked songs", items, err
	})
}

// ---- layout ---------------------------------------------------------------

func (a *App) layout(gtx C) D {
	paint.Fill(gtx.Ops, colBg)
	a.mu.Lock()
	defer a.mu.Unlock()
	return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
		layout.Flexed(1, func(gtx C) D {
			return layout.Flex{}.Layout(gtx,
				layout.Rigid(a.layoutSidebar),
				layout.Flexed(1, a.layoutMain),
			)
		}),
		layout.Rigid(a.layoutPlayerBar),
	)
}

func fill(gtx C, col color.NRGBA, w layout.Widget) D {
	return layout.Background{}.Layout(gtx, func(gtx C) D {
		defer clip.Rect{Max: gtx.Constraints.Min}.Push(gtx.Ops).Pop()
		paint.Fill(gtx.Ops, col)
		return D{Size: gtx.Constraints.Min}
	}, w)
}

func rounded(gtx C, col color.NRGBA, r unit.Dp, w layout.Widget) D {
	return layout.Background{}.Layout(gtx, func(gtx C) D {
		rr := gtx.Dp(r)
		defer clip.UniformRRect(image.Rectangle{Max: gtx.Constraints.Min}, rr).Push(gtx.Ops).Pop()
		paint.Fill(gtx.Ops, col)
		return D{Size: gtx.Constraints.Min}
	}, w)
}

func (a *App) label(size unit.Sp, txt string, col color.NRGBA, bold bool) material.LabelStyle {
	l := material.Label(a.th, size, txt)
	l.Color = col
	l.MaxLines = 1
	if bold {
		l.Font.Weight = font.SemiBold
	}
	return l
}

func (a *App) layoutSidebar(gtx C) D {
	gtx.Constraints.Min.X = gtx.Dp(210)
	gtx.Constraints.Max.X = gtx.Constraints.Min.X
	gtx.Constraints.Min.Y = gtx.Constraints.Max.Y
	return fill(gtx, colSide, func(gtx C) D {
		entries := []struct {
			icon *widget.Icon
			name string
			p    page
		}{
			{icSearch, "Search", pageSearch},
			{icLiked, "Liked songs", pageLiked},
			{icQueue, "Queue", pageQueue},
			{icSettings, "Settings", pageSettings},
		}
		for i, e := range entries {
			if a.nav[i].Clicked(gtx) {
				a.page = e.p
				a.browse = nil
				if e.p == pageLiked && a.liked.items == nil && !a.liked.loading {
					a.loadLiked()
				}
			}
		}
		children := []layout.FlexChild{
			layout.Rigid(func(gtx C) D {
				return layout.Inset{Left: 20, Top: 20, Bottom: 16}.Layout(gtx, func(gtx C) D {
					return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
						layout.Rigid(func(gtx C) D {
							gtx.Constraints.Min = image.Pt(gtx.Dp(26), gtx.Dp(26))
							return icPlayAll.Layout(gtx, colAccent)
						}),
						layout.Rigid(layout.Spacer{Width: 8}.Layout),
						layout.Rigid(a.label(20, "Cobham Music", colText, true).Layout),
					)
				})
			}),
		}
		for i, e := range entries {
			i, e := i, e
			children = append(children, layout.Rigid(func(gtx C) D {
				return layout.Inset{Left: 8, Right: 8, Bottom: 2}.Layout(gtx, func(gtx C) D {
					return a.nav[i].Layout(gtx, func(gtx C) D {
						gtx.Constraints.Min.X = gtx.Constraints.Max.X
						bg := color.NRGBA{}
						if a.page == e.p {
							bg = colActive
						} else if a.nav[i].Hovered() {
							bg = colHover
						}
						return rounded(gtx, bg, 8, func(gtx C) D {
							return layout.UniformInset(10).Layout(gtx, func(gtx C) D {
								return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
									layout.Rigid(func(gtx C) D {
										gtx.Constraints.Min = image.Pt(gtx.Dp(22), gtx.Dp(22))
										return e.icon.Layout(gtx, colText)
									}),
									layout.Rigid(layout.Spacer{Width: 14}.Layout),
									layout.Rigid(a.label(15, e.name, colText, a.page == e.p).Layout),
								)
							})
						})
					})
				})
			}))
		}
		return layout.Flex{Axis: layout.Vertical}.Layout(gtx, children...)
	})
}

func (a *App) layoutMain(gtx C) D {
	gtx.Constraints.Min = gtx.Constraints.Max
	return layout.Inset{Left: 24, Right: 24, Top: 16}.Layout(gtx, func(gtx C) D {
		if a.initErr != "" {
			return a.label(14, "Audio unavailable: "+a.initErr, colError, false).Layout(gtx)
		}
		switch {
		case len(a.browse) > 0:
			return a.layoutBrowse(gtx)
		case a.page == pageSearch:
			return a.layoutSearch(gtx)
		case a.page == pageLiked:
			return a.layoutResults(gtx, a.liked, "Liked songs")
		case a.page == pageQueue:
			return a.layoutQueue(gtx)
		default:
			return a.layoutSettings(gtx)
		}
	})
}

func (a *App) layoutSearch(gtx C) D {
	for {
		ev, ok := a.searchEd.Update(gtx)
		if !ok {
			break
		}
		if _, ok := ev.(widget.SubmitEvent); ok {
			a.doSearch()
		}
	}
	if a.searchBtn.Clicked(gtx) {
		a.doSearch()
	}
	for i := range a.filters {
		if a.filters[i].Clicked(gtx) && a.filter != ytm.Filter(i) {
			a.filter = ytm.Filter(i)
			a.doSearch()
		}
	}
	return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
		layout.Rigid(func(gtx C) D {
			return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
				layout.Flexed(1, func(gtx C) D {
					return rounded(gtx, colBar, 8, func(gtx C) D {
						return layout.Inset{Left: 14, Right: 14, Top: 10, Bottom: 10}.Layout(gtx, func(gtx C) D {
							e := material.Editor(a.th, &a.searchEd, "Search songs, albums, artists…")
							e.HintColor = colDim
							return e.Layout(gtx)
						})
					})
				}),
				layout.Rigid(layout.Spacer{Width: 8}.Layout),
				layout.Rigid(func(gtx C) D {
					b := material.IconButton(a.th, &a.searchBtn, icSearch, "Search")
					b.Background = colBar
					b.Inset = layout.UniformInset(9)
					return b.Layout(gtx)
				}),
			)
		}),
		layout.Rigid(func(gtx C) D {
			return layout.Inset{Top: 12, Bottom: 8}.Layout(gtx, func(gtx C) D {
				var chips []layout.FlexChild
				for i := range a.filters {
					i := i
					chips = append(chips, layout.Rigid(func(gtx C) D {
						return layout.Inset{Right: 8}.Layout(gtx, func(gtx C) D {
							return a.filters[i].Layout(gtx, func(gtx C) D {
								bg, fg := colBar, colText
								if a.filter == ytm.Filter(i) {
									bg, fg = colText, colBg
								}
								return rounded(gtx, bg, 8, func(gtx C) D {
									return layout.Inset{Left: 12, Right: 12, Top: 6, Bottom: 6}.Layout(gtx,
										a.label(13, ytm.Filter(i).String(), fg, false).Layout)
								})
							})
						})
					}))
				}
				return layout.Flex{}.Layout(gtx, chips...)
			})
		}),
		layout.Flexed(1, func(gtx C) D {
			if a.search.title == "" && !a.search.loading {
				return layout.Center.Layout(gtx,
					a.label(15, "Search YouTube Music to start listening", colDim, false).Layout)
			}
			return a.layoutResults(gtx, a.search, a.search.title)
		}),
	)
}

func (a *App) layoutBrowse(gtx C) D {
	rs := a.browse[len(a.browse)-1]
	if a.back.Clicked(gtx) {
		a.browse = a.browse[:len(a.browse)-1]
		gtx.Execute(op.InvalidateCmd{})
		return D{Size: gtx.Constraints.Max}
	}
	return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
		layout.Rigid(func(gtx C) D {
			b := material.IconButton(a.th, &a.back, icBack, "Back")
			b.Background = colBar
			b.Inset = layout.UniformInset(8)
			return b.Layout(gtx)
		}),
		layout.Flexed(1, func(gtx C) D {
			return a.layoutResults(gtx, rs, rs.title)
		}),
	)
}

// layoutResults draws a title, a "Play all" button and the item list.
func (a *App) layoutResults(gtx C, rs *resultSet, title string) D {
	playable := 0
	for _, it := range rs.items {
		if it.Playable() {
			playable++
		}
	}
	if rs.playAll.Clicked(gtx) && a.player != nil && playable > 0 {
		a.player.PlayList(rs.items, 0)
	}
	for i := range rs.rows {
		it := rs.items[i]
		r := &rs.rows[i]
		if r.open.Clicked(gtx) {
			switch {
			case it.Playable() && a.player != nil:
				a.player.PlayList(rs.items, i)
			case it.BrowseID != "":
				a.openBrowse(it)
				gtx.Execute(op.InvalidateCmd{})
			}
		}
		if r.next.Clicked(gtx) && a.player != nil {
			a.player.PlayNext(it)
		}
		if r.add.Clicked(gtx) && a.player != nil {
			a.player.Enqueue(it)
		}
	}
	return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
		layout.Rigid(func(gtx C) D {
			return layout.Inset{Top: 8, Bottom: 8}.Layout(gtx, func(gtx C) D {
				return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
					layout.Flexed(1, a.label(22, title, colText, true).Layout),
					layout.Rigid(func(gtx C) D {
						if playable == 0 {
							return D{}
						}
						b := material.Button(a.th, &rs.playAll, "Play all")
						b.CornerRadius = 18
						return b.Layout(gtx)
					}),
				)
			})
		}),
		layout.Flexed(1, func(gtx C) D {
			switch {
			case rs.loading:
				return layout.Center.Layout(gtx, func(gtx C) D {
					gtx.Constraints.Max = image.Pt(gtx.Dp(36), gtx.Dp(36))
					return material.Loader(a.th).Layout(gtx)
				})
			case rs.err != "":
				l := material.Label(a.th, 14, rs.err)
				l.Color = colError
				return l.Layout(gtx)
			case len(rs.items) == 0:
				return a.label(14, "Nothing here.", colDim, false).Layout(gtx)
			}
			return material.List(a.th, &rs.list).Layout(gtx, len(rs.items), func(gtx C, i int) D {
				return a.layoutItem(gtx, rs.items[i], &rs.rows[i])
			})
		}),
	)
}

func (a *App) thumb(gtx C, url string, size unit.Dp, round bool) D {
	px := gtx.Dp(size)
	sz := image.Pt(px, px)
	r := gtx.Dp(4)
	if round {
		r = px / 2
	}
	defer clip.UniformRRect(image.Rectangle{Max: sz}, r).Push(gtx.Ops).Pop()
	imgOp, ok := a.imgs.get(url)
	if !ok {
		paint.Fill(gtx.Ops, colPlaceho)
		return D{Size: sz}
	}
	gtx.Constraints = layout.Exact(sz)
	return widget.Image{Src: imgOp, Fit: widget.Cover, Position: layout.Center}.Layout(gtx)
}

func (a *App) currentID() string {
	if a.player == nil {
		return ""
	}
	if it, ok := a.player.State().Current(); ok {
		return it.VideoID
	}
	return ""
}

func (a *App) smallIconButton(gtx C, clk *widget.Clickable, ic *widget.Icon, desc string) D {
	b := material.IconButton(a.th, clk, ic, desc)
	b.Background = color.NRGBA{}
	b.Color = colDim
	b.Size = 20
	b.Inset = layout.UniformInset(6)
	return b.Layout(gtx)
}

func (a *App) layoutItem(gtx C, it ytm.Item, r *row) D {
	current := it.Playable() && it.VideoID == a.currentID()
	return r.open.Layout(gtx, func(gtx C) D {
		gtx.Constraints.Min.X = gtx.Constraints.Max.X
		bg := color.NRGBA{}
		if r.open.Hovered() {
			bg = colHover
		}
		return rounded(gtx, bg, 6, func(gtx C) D {
			return layout.UniformInset(6).Layout(gtx, func(gtx C) D {
				line2 := it.Subtitle
				if it.Playable() {
					line2 = it.Artists
					if it.Album != "" && it.Album != it.Title {
						line2 += " • " + it.Album
					}
				}
				titleCol := colText
				if current {
					titleCol = colAccent
				}
				children := []layout.FlexChild{
					layout.Rigid(func(gtx C) D { return a.thumb(gtx, it.Thumbnail, 44, it.Kind == ytm.KindArtist) }),
					layout.Rigid(layout.Spacer{Width: 14}.Layout),
					layout.Flexed(1, func(gtx C) D {
						return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
							layout.Rigid(a.label(15, it.Title, titleCol, true).Layout),
							layout.Rigid(a.label(13, line2, colDim, false).Layout),
						)
					}),
				}
				if it.Playable() {
					children = append(children,
						layout.Rigid(a.label(13, it.Duration, colDim, false).Layout),
						layout.Rigid(layout.Spacer{Width: 8}.Layout),
						layout.Rigid(func(gtx C) D { return a.smallIconButton(gtx, &r.next, icPlayNext, "Play next") }),
						layout.Rigid(func(gtx C) D { return a.smallIconButton(gtx, &r.add, icAddQueue, "Add to queue") }),
					)
				} else {
					children = append(children, layout.Rigid(func(gtx C) D {
						gtx.Constraints.Min = image.Pt(gtx.Dp(22), gtx.Dp(22))
						return icChevron.Layout(gtx, colDim)
					}))
				}
				return layout.Flex{Alignment: layout.Middle}.Layout(gtx, children...)
			})
		})
	})
}

func (a *App) layoutQueue(gtx C) D {
	if a.player == nil {
		return D{}
	}
	st := a.player.State()
	if len(a.queueRows) != len(st.Queue) {
		a.queueRows = make([]row, len(st.Queue))
	}
	for i := range a.queueRows {
		if a.queueRows[i].open.Clicked(gtx) {
			a.player.Jump(i)
		}
		if a.queueRows[i].add.Clicked(gtx) {
			a.player.Remove(i)
		}
	}
	if a.clearQ.Clicked(gtx) {
		a.player.ClearQueue()
	}
	return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
		layout.Rigid(func(gtx C) D {
			return layout.Inset{Top: 8, Bottom: 8}.Layout(gtx, func(gtx C) D {
				return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
					layout.Flexed(1, a.label(22, fmt.Sprintf("Queue (%d)", len(st.Queue)), colText, true).Layout),
					layout.Rigid(func(gtx C) D {
						if len(st.Queue) == 0 {
							return D{}
						}
						b := material.Button(a.th, &a.clearQ, "Clear")
						b.Background = colBar
						b.CornerRadius = 18
						return b.Layout(gtx)
					}),
				)
			})
		}),
		layout.Flexed(1, func(gtx C) D {
			if len(st.Queue) == 0 {
				return a.label(14, "The queue is empty. Add songs from search.", colDim, false).Layout(gtx)
			}
			return material.List(a.th, &a.queueList).Layout(gtx, len(st.Queue), func(gtx C, i int) D {
				it := st.Queue[i]
				r := &a.queueRows[i]
				return r.open.Layout(gtx, func(gtx C) D {
					gtx.Constraints.Min.X = gtx.Constraints.Max.X
					bg := color.NRGBA{}
					if i == st.Index {
						bg = colActive
					} else if r.open.Hovered() {
						bg = colHover
					}
					return rounded(gtx, bg, 6, func(gtx C) D {
						return layout.UniformInset(6).Layout(gtx, func(gtx C) D {
							titleCol := colText
							if i == st.Index {
								titleCol = colAccent
							}
							return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
								layout.Rigid(func(gtx C) D {
									gtx.Constraints.Min.X = gtx.Dp(28)
									return a.label(13, fmt.Sprint(i+1), colDim, false).Layout(gtx)
								}),
								layout.Rigid(func(gtx C) D { return a.thumb(gtx, it.Thumbnail, 40, false) }),
								layout.Rigid(layout.Spacer{Width: 14}.Layout),
								layout.Flexed(1, func(gtx C) D {
									return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
										layout.Rigid(a.label(15, it.Title, titleCol, true).Layout),
										layout.Rigid(a.label(13, it.Artists, colDim, false).Layout),
									)
								}),
								layout.Rigid(a.label(13, it.Duration, colDim, false).Layout),
								layout.Rigid(layout.Spacer{Width: 8}.Layout),
								layout.Rigid(func(gtx C) D { return a.smallIconButton(gtx, &r.add, icRemove, "Remove") }),
							)
						})
					})
				})
			})
		}),
	)
}

func (a *App) layoutSettings(gtx C) D {
	if a.saveBtn.Clicked(gtx) {
		a.cfg.Cookie = strings.TrimSpace(a.cookieEd.Text())
		a.cfg.YtdlpArgs = strings.TrimSpace(a.argsEd.Text())
		player.ExtraYtdlpArgs = a.cfg.ytdlpArgs()
		a.api = ytm.New(a.cfg.Cookie)
		if a.player != nil {
			a.player.SetAPI(a.api)
		}
		a.liked = newResultSet()
		if err := a.cfg.save(); err != nil {
			a.saveMsg = "Could not save: " + err.Error()
		} else if a.api.SignedIn() {
			a.saveMsg = "Saved. Signed in with your cookie."
		} else if a.cfg.Cookie != "" {
			a.saveMsg = "Saved, but the cookie has no SAPISID – you are not signed in."
		} else {
			a.saveMsg = "Saved. Using YouTube Music without an account."
		}
	}
	field := func(title, help string, ed *widget.Editor, hint string) layout.FlexChild {
		return layout.Rigid(func(gtx C) D {
			return layout.Inset{Bottom: 20}.Layout(gtx, func(gtx C) D {
				return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
					layout.Rigid(a.label(15, title, colText, true).Layout),
					layout.Rigid(func(gtx C) D {
						l := material.Label(a.th, 13, help)
						l.Color = colDim
						return layout.Inset{Top: 2, Bottom: 6}.Layout(gtx, l.Layout)
					}),
					layout.Rigid(func(gtx C) D {
						return rounded(gtx, colBar, 8, func(gtx C) D {
							return layout.UniformInset(10).Layout(gtx, func(gtx C) D {
								e := material.Editor(a.th, ed, hint)
								e.HintColor = colDim
								return e.Layout(gtx)
							})
						})
					}),
				)
			})
		})
	}
	status := "Not signed in"
	if a.api.SignedIn() {
		status = "Signed in (cookie)"
	}
	return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
		layout.Rigid(func(gtx C) D {
			return layout.Inset{Top: 8, Bottom: 16}.Layout(gtx, a.label(22, "Settings", colText, true).Layout)
		}),
		layout.Rigid(func(gtx C) D {
			return layout.Inset{Bottom: 16}.Layout(gtx, a.label(14, "Account: "+status, colDim, false).Layout)
		}),
		field("YouTube Music cookie",
			"Open music.youtube.com signed in, press F12 › Network, click any request to music.youtube.com and copy the whole “Cookie” request header here. Stored only in "+configPath()+".",
			&a.cookieEd, "SAPISID=…; __Secure-3PAPISID=…; …"),
		field("Extra yt-dlp arguments",
			"Optional. E.g. --cookies-from-browser firefox  (helps with age-restricted or Premium-only songs).",
			&a.argsEd, "--cookies-from-browser firefox"),
		layout.Rigid(func(gtx C) D {
			return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
				layout.Rigid(func(gtx C) D {
					b := material.Button(a.th, &a.saveBtn, "Save")
					b.CornerRadius = 18
					return b.Layout(gtx)
				}),
				layout.Rigid(layout.Spacer{Width: 12}.Layout),
				layout.Rigid(a.label(13, a.saveMsg, colDim, false).Layout),
			)
		}),
	)
}

func fmtDur(d time.Duration) string {
	s := int(d.Seconds())
	if s >= 3600 {
		return fmt.Sprintf("%d:%02d:%02d", s/3600, s/60%60, s%60)
	}
	return fmt.Sprintf("%d:%02d", s/60, s%60)
}

func (a *App) layoutPlayerBar(gtx C) D {
	if a.player == nil {
		return D{}
	}
	p := a.player
	if a.prev.Clicked(gtx) {
		p.Prev()
	}
	if a.playPause.Clicked(gtx) {
		p.TogglePause()
	}
	if a.next.Clicked(gtx) {
		go p.Next() // may fetch autoplay songs
	}
	if a.volume.Update(gtx) {
		p.SetVolume(float64(a.volume.Value))
	}
	if a.autoplay.Update(gtx) {
		p.SetAutoplay(a.autoplay.Value)
	}
	st := p.State()
	if a.seek.Update(gtx) {
		a.seekPending = true
	}
	if a.seekPending && !a.seek.Dragging() {
		a.seekPending = false
		if st.Dur > 0 {
			p.Seek(time.Duration(float64(a.seek.Value) * float64(st.Dur)))
		}
	} else if !a.seek.Dragging() && !a.seekPending {
		if st.Dur > 0 {
			a.seek.Value = float32(st.Pos) / float32(st.Dur)
		} else {
			a.seek.Value = 0
		}
	}
	pos := st.Pos
	if a.seek.Dragging() && st.Dur > 0 {
		pos = time.Duration(float64(a.seek.Value) * float64(st.Dur))
	}
	cur, has := st.Current()

	gtx.Constraints.Min.X = gtx.Constraints.Max.X
	gtx.Constraints.Min.Y = gtx.Dp(84)
	return fill(gtx, colBar, func(gtx C) D {
		return layout.Inset{Left: 16, Right: 16, Top: 10, Bottom: 10}.Layout(gtx, func(gtx C) D {
			return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
				// Now playing
				layout.Flexed(0.3, func(gtx C) D {
					if !has {
						return a.label(14, "Nothing playing", colDim, false).Layout(gtx)
					}
					sub := cur.Artists
					subCol := colDim
					if st.Err != "" {
						sub, subCol = st.Err, colError
					} else if st.Loading {
						sub = "Loading…"
					}
					return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
						layout.Rigid(func(gtx C) D { return a.thumb(gtx, cur.Thumbnail, 56, false) }),
						layout.Rigid(layout.Spacer{Width: 12}.Layout),
						layout.Flexed(1, func(gtx C) D {
							return layout.Flex{Axis: layout.Vertical}.Layout(gtx,
								layout.Rigid(a.label(15, cur.Title, colText, true).Layout),
								layout.Rigid(a.label(13, sub, subCol, false).Layout),
							)
						}),
					)
				}),
				// Transport + seek
				layout.Flexed(0.45, func(gtx C) D {
					return layout.Flex{Axis: layout.Vertical, Alignment: layout.Middle}.Layout(gtx,
						layout.Rigid(func(gtx C) D {
							return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
								layout.Rigid(func(gtx C) D { return a.transportButton(gtx, &a.prev, icPrev, false) }),
								layout.Rigid(layout.Spacer{Width: 10}.Layout),
								layout.Rigid(func(gtx C) D {
									ic := icPlay
									if st.Playing {
										ic = icPause
									}
									return a.transportButton(gtx, &a.playPause, ic, true)
								}),
								layout.Rigid(layout.Spacer{Width: 10}.Layout),
								layout.Rigid(func(gtx C) D { return a.transportButton(gtx, &a.next, icNext, false) }),
							)
						}),
						layout.Rigid(func(gtx C) D {
							return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
								layout.Rigid(func(gtx C) D {
									gtx.Constraints.Min.X = gtx.Dp(44)
									return layout.E.Layout(gtx, a.label(12, fmtDur(pos), colDim, false).Layout)
								}),
								layout.Flexed(1, func(gtx C) D {
									s := material.Slider(a.th, &a.seek)
									s.Color = colText
									return s.Layout(gtx)
								}),
								layout.Rigid(func(gtx C) D {
									gtx.Constraints.Min.X = gtx.Dp(44)
									return a.label(12, fmtDur(st.Dur), colDim, false).Layout(gtx)
								}),
							)
						}),
					)
				}),
				// Volume + autoplay
				layout.Flexed(0.25, func(gtx C) D {
					return layout.E.Layout(gtx, func(gtx C) D {
						return layout.Flex{Alignment: layout.Middle}.Layout(gtx,
							layout.Rigid(func(gtx C) D {
								cb := material.CheckBox(a.th, &a.autoplay, "Autoplay")
								cb.Color, cb.IconColor, cb.Size, cb.TextSize = colDim, colAccent, 20, 13
								return cb.Layout(gtx)
							}),
							layout.Rigid(layout.Spacer{Width: 12}.Layout),
							layout.Rigid(func(gtx C) D {
								gtx.Constraints.Min = image.Pt(gtx.Dp(20), gtx.Dp(20))
								return icVolume.Layout(gtx, colDim)
							}),
							layout.Rigid(func(gtx C) D {
								gtx.Constraints.Min.X = gtx.Dp(110)
								gtx.Constraints.Max.X = gtx.Dp(110)
								s := material.Slider(a.th, &a.volume)
								s.Color = colText
								return s.Layout(gtx)
							}),
						)
					})
				}),
			)
		})
	})
}

func (a *App) transportButton(gtx C, clk *widget.Clickable, ic *widget.Icon, primary bool) D {
	b := material.IconButton(a.th, clk, ic, "")
	if primary {
		b.Background, b.Color, b.Size = colText, colBg, 28
		b.Inset = layout.UniformInset(6)
	} else {
		b.Background, b.Color, b.Size = color.NRGBA{}, colText, 26
		b.Inset = layout.UniformInset(4)
	}
	return b.Layout(gtx)
}
