// Command ytmcli is a tiny debugging tool for the ytm package.
//
//	ytmcli search "query" [songs|videos|albums|artists|playlists]
//	ytmcli browse BROWSE_ID
//	ytmcli radio VIDEO_ID
package main

import (
	"context"
	"fmt"
	"os"

	"cobham-music/internal/ytm"
)

func main() {
	if len(os.Args) < 3 {
		fmt.Fprintln(os.Stderr, "usage: ytmcli search|browse|radio ARG [filter]")
		os.Exit(2)
	}
	c := ytm.New(os.Getenv("YTM_COOKIE"))
	ctx := context.Background()
	var items []ytm.Item
	var err error
	switch os.Args[1] {
	case "search":
		f := ytm.FilterSongs
		if len(os.Args) > 3 {
			for i := ytm.FilterSongs; i <= ytm.FilterPlaylists; i++ {
				if equalFold(i.String(), os.Args[3]) {
					f = i
				}
			}
		}
		items, err = c.Search(ctx, os.Args[2], f)
	case "browse":
		var title string
		title, items, err = c.Browse(ctx, os.Args[2])
		fmt.Println("==", title)
	case "radio":
		items, err = c.Radio(ctx, os.Args[2])
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
	for _, it := range items {
		fmt.Printf("[%d] %-40.40s | %-25.25s | %-20.20s | %6s | v=%s b=%s thumb=%t\n",
			it.Kind, it.Title, it.Artists, it.Album, it.Duration, it.VideoID, it.BrowseID, it.Thumbnail != "")
	}
}

func equalFold(a, b string) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		x, y := a[i]|0x20, b[i]|0x20
		if x != y {
			return false
		}
	}
	return true
}
