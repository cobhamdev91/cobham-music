package main

import (
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
)

// Config is stored in ~/.config/cobham-music/config.json (mode 0600: it holds
// your YouTube cookie).
type Config struct {
	Cookie    string  `json:"cookie"`
	YtdlpArgs string  `json:"ytdlp_args"`
	Volume    float64 `json:"volume"`
}

func configPath() string {
	dir, err := os.UserConfigDir()
	if err != nil {
		dir = "."
	}
	return filepath.Join(dir, "cobham-music", "config.json")
}

func loadConfig() Config {
	cfg := Config{Volume: 0.8}
	if b, err := os.ReadFile(configPath()); err == nil {
		_ = json.Unmarshal(b, &cfg)
	}
	return cfg
}

func (c Config) save() error {
	p := configPath()
	if err := os.MkdirAll(filepath.Dir(p), 0o700); err != nil {
		return err
	}
	b, _ := json.MarshalIndent(c, "", "  ")
	return os.WriteFile(p, b, 0o600)
}

func (c Config) ytdlpArgs() []string { return strings.Fields(c.YtdlpArgs) }
