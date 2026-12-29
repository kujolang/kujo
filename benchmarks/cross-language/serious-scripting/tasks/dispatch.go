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
		Tool      string
		ID, Units int
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	result := []int{}
	for _, c := range data {
		if (c.Tool == "read" || c.Tool == "search") && c.Units <= 500 {
			result = append(result, c.ID)
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
