package main

import (
	"bytes"
	"encoding/json"
	"os"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	result := []int{}
	for _, line := range bytes.Split(raw, []byte{'\n'}) {
		if len(line) == 0 {
			continue
		}
		var row struct{ ID, Cost int }
		if err := json.Unmarshal(line, &row); err != nil {
			panic(err)
		}
		if row.Cost >= 750 {
			result = append(result, row.ID)
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
