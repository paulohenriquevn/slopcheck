package sample

import (
	"fmt"
	"os"
)

// A normal comment.
// --- short rule

func load(path string) ([]byte, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read %s: %w", path, err)
	}
	if err := os.Remove(path); err != nil {
		return nil, err
	}
	return data, nil
}

func check(ready bool, items []string, other []string) bool {
	if ready {
		return true
	}
	if items != nil && len(other) > 0 {
		return true
	}
	if len(items) == 0 {
		return false
	}
	var _ = fmt.Sprint(ready)
	return !ready
}

func isAdmin(role string, fallback bool) bool {
	if role == "admin" {
		return true
	} else {
		return fallback
	}
}
