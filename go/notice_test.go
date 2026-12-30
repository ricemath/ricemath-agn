package agn

import (
	"bytes"
	"os"
	"testing"
)

// TestNoticeCopyMatchesRoot checks that go/NOTICE is the root NOTICE file, so each copy of the library carries the same licence texts.
func TestNoticeCopyMatchesRoot(t *testing.T) {
	root, err := os.ReadFile("../NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	copy, err := os.ReadFile("NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(root, copy) {
		t.Fatal("go/NOTICE differs from NOTICE; copy the root file over it")
	}
}
