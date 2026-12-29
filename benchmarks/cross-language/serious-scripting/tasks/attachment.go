package main

import (
	"encoding/base64"
	"encoding/json"
	"os"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	result := base64.StdEncoding.EncodeToString(raw)
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
