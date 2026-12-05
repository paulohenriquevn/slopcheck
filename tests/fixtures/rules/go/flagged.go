package sample

import "os"

// ================================================================ expect: section-banner-comment
// Loading
// ---------------------------------------------------------------- expect: section-banner-comment

func load(path string) []byte {
	data, err := os.ReadFile(path)
	// expect-next: empty-error-branch
	if err != nil {
	}
	_ = os.Remove(path) // expect: discarded-result
	return data
}

func check(ready bool, items []string, index map[string]int) bool {
	if ready == true { // expect: bool-literal-comparison
		return true
	}
	if ready != false { // expect: bool-literal-comparison
		return false
	}
	if items != nil && len(items) > 0 { // expect: redundant-nil-len-check
		return true
	}
	if index == nil || len(index) == 0 { // expect: redundant-nil-len-check
		return false
	}
	return ready
}

func isAdmin(role string) bool {
	// expect-next: if-else-returns-bool
	if role == "admin" {
		return true
	} else {
		return false
	}
}
