package main

import (
	"encoding/json"
	"os"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	var data []struct {
		Tool  string
		Units int
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	rates := map[string]int{"read": 2, "search": 5, "delete": 7}
	result := 0
	for _, c := range data {
		result += rates[c.Tool] * c.Units
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
