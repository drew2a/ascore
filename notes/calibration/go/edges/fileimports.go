// Prints the import paths of each Go file named on standard input, one JSON
// line per file. Only the import block is parsed, by the Go parser itself, so
// that no import is read with a pattern.
package main

import (
	"bufio"
	"encoding/json"
	"go/parser"
	"go/token"
	"os"
	"strconv"
)

type result struct {
	File    string   `json:"file"`
	Imports []string `json:"imports"`
}

func main() {
	out := json.NewEncoder(os.Stdout)
	in := bufio.NewScanner(os.Stdin)
	in.Buffer(make([]byte, 1<<20), 1<<20)
	for in.Scan() {
		name := in.Text()
		found := result{File: name, Imports: []string{}}
		// A file with a syntax error still gives the imports that parsed.
		file, _ := parser.ParseFile(token.NewFileSet(), name, nil, parser.ImportsOnly)
		if file != nil {
			for _, spec := range file.Imports {
				if path, err := strconv.Unquote(spec.Path.Value); err == nil {
					found.Imports = append(found.Imports, path)
				}
			}
		}
		out.Encode(found)
	}
}
