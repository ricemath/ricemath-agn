// Package fixture reads the reference data of the repository in place (tests/data/<module>.tsv).
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Row is one reference row: the tab separated fields after the header.
type Row []string

// Root finds the repository root: the nearest parent folder that holds Cargo.toml and tests/data.
func Root() (string, error) {
	dir, err := os.Getwd()
	if err != nil {
		return "", err
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "tests", "data")); err == nil {
			if _, err := os.Stat(filepath.Join(dir, "Cargo.toml")); err == nil {
				return dir, nil
			}
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return "", fmt.Errorf("fixture: repository root not found")
		}
		dir = parent
	}
}

// Rows reads tests/data/<module>.tsv without its header. It is an error when the file has no rows.
func Rows(module string) ([]Row, error) {
	root, err := Root()
	if err != nil {
		return nil, err
	}
	file, err := os.Open(filepath.Join(root, "tests", "data", module+".tsv"))
	if err != nil {
		return nil, err
	}
	defer func() { _ = file.Close() }()
	var rows []Row
	scanner := bufio.NewScanner(file)
	scanner.Buffer(make([]byte, 1<<20), 1<<20)
	first := true
	for scanner.Scan() {
		if first {
			first = false
			continue
		}
		if line := scanner.Text(); line != "" {
			rows = append(rows, Row(strings.Split(line, "\t")))
		}
	}
	if err := scanner.Err(); err != nil {
		return nil, err
	}
	if len(rows) == 0 {
		return nil, fmt.Errorf("fixture: no reference rows in %s", module)
	}
	return rows, nil
}

// Floats parses numbers with ';' between them.
func Floats(text string) ([]float64, error) {
	var out []float64
	for _, part := range strings.Split(text, ";") {
		v, err := strconv.ParseFloat(part, 64)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}
