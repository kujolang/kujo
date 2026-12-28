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
	var data []struct {
		Run    string
		Status int
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	last := map[string]int{}
	for _, e := range data {
		last[e.Run] = e.Status
	}
	result := []string{}
	for run, status := range last {
		if status == 429 || status == 503 {
			result = append(result, run)
		}
	}
	sort.Strings(result)
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
