package main

import (
	"encoding/json"
	"os"
	"sort"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	var data []int
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	sort.Ints(data)
	result := data
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
