package main

import (
	"encoding/json"
	"log"
	"net/http"
	"os"
	"time"
)

var startedAt = time.Now()

type health struct {
	Status string `json:"status"`
	Uptime string `json:"uptime"`
}

func healthHandler(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(health{
		Status: "ok",
		Uptime: time.Since(startedAt).Round(time.Second).String(),
	})
}

func main() {
	addr := ":8080"
	if p := os.Getenv("PORT"); p != "" {
		addr = ":" + p
	}

	mux := http.NewServeMux()
	mux.HandleFunc("GET /healthz", healthHandler)
	mux.HandleFunc("GET /hello/{name}", func(w http.ResponseWriter, r *http.Request) {
		w.Write([]byte("Hello, " + r.PathValue("name") + "!\n"))
	})

	log.Printf("listening on %s", addr)
	log.Fatal(http.ListenAndServe(addr, logging(mux)))
}
