package main

import (
	"encoding/json"
	"os"
)

func main() {
	result := 1
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
