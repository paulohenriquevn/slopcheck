// Package shapes is the Go fixture. scb-check does not support Go, so the
// expected counts in tests/go.rs were worked out by hand from the model.
package shapes

import (
	"errors"
	"fmt"
)

/* A block comment
   over two lines. */
type Shape struct {
	Name   string
	Radius float64
}

type Registry struct {
	shapes map[string]Shape
	limit  int
}

func (r *Registry) Insert(name string, shape Shape) error {
	if len(r.shapes) >= r.limit {
		return errors.New("full")
	}
	if name == "" || len(name) > 32 {
		return fmt.Errorf("bad name: %q", name)
	}
	r.shapes[name] = shape
	return nil
}

func Classify(value float64, kinds []string) string {
	if value < 0 {
		return "negative"
	} else if value == 0 {
		return "zero"
	}
	result := "other"
	for _, kind := range kinds {
		if kind == "small" && value < 10 {
			result = kind
			break
		}
		if kind == "large" || value > 1000 {
			result = kind
			continue
		}
	}
	for value > 100 {
		value /= 10
	}
	switch result {
	case "small":
		return "s"
	case "large":
		return "l"
	}
	scale := func(v float64) float64 {
		if v > 1 {
			return v
		}
		return 1
	}
	if scale(value) > 5 {
		result = "scaled"
	}
	return result
}

func Names(registry *Registry) []string {
	out := []string{}
	for name := range registry.shapes {
		if name == "" {
			continue
		}
		out = append(out, name)
	}
	return out
}

func Labels(source *Registry) []string {
	acc := []string{}
	for label := range source.shapes {
		if label == "" {
			continue
		}
		acc = append(acc, label)
	}
	return acc
}
