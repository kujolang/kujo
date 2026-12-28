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
	var data [][]string
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	result := map[string][]int{}
	for i, doc := range data {
		for _, word := range doc {
			ids := result[word]
			if len(ids) == 0 || ids[len(ids)-1] != i {
				result[word] = append(ids, i)
			}
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
