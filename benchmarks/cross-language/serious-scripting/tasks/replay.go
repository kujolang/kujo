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
	var data struct {
		Keys []string
		Tape map[string]int
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	result := []int{}
	for _, key := range data.Keys {
		v, ok := data.Tape[key]
		if !ok {
			v = -1
		}
		result = append(result, v)
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
