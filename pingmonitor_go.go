// pingmonitor_go.go — Ping Monitor с графиками на Go

package main

import (
	"bufio"
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"strconv"
	"sync"
	"time"
)

const (
	HOST      = "8.8.8.8"
	INTERVAL  = 1
	MAX_POINTS = 60
)

var (
	pings   = make([]float64, 0, MAX_POINTS)
	mu      sync.Mutex
	minVal  float64
	maxVal  float64
	avgVal  float64
	lossVal float64
)

func ping() float64 {
	cmd := exec.Command("ping", "-c", "1", HOST)
	out, err := cmd.Output()
	if err != nil {
		return -1
	}
	re := regexp.MustCompile(`time[=<](\d+\.?\d*)\s*ms`)
	match := re.FindStringSubmatch(string(out))
	if len(match) > 1 {
		val, _ := strconv.ParseFloat(match[1], 64)
		return val
	}
	return -1
}

func updateStats() {
	mu.Lock()
	defer mu.Unlock()
	vals := []float64{}
	for _, p := range pings {
		if p > 0 {
			vals = append(vals, p)
		}
	}
	if len(vals) > 0 {
		minVal = vals[0]
		maxVal = vals[0]
		sum := 0.0
		for _, v := range vals {
			if v < minVal {
				minVal = v
			}
			if v > maxVal {
				maxVal = v
			}
			sum += v
		}
		avgVal = sum / float64(len(vals))
		lossVal = (1.0 - float64(len(vals))/float64(len(pings))) * 100.0
	} else {
		minVal, maxVal, avgVal, lossVal = 0, 0, 0, 0
	}
}

func drawGraph() {
	mu.Lock()
	defer mu.Unlock()
	fmt.Print("\033[H\033[2J")
	fmt.Println("🌐 Ping Monitor Pro — Go Edition")
	fmt.Printf("Хост: %s  |  Интервал: %dс\n", HOST, INTERVAL)
	fmt.Printf("Статистика: мин=%.1fms  макс=%.1fms  сред=%.1fms  потерь=%.1f%%\n", minVal, maxVal, avgVal, lossVal)
	fmt.Println("\nГрафик задержки (последние 60 сек):")
	if len(pings) == 0 {
		return
	}
	maxPing := maxVal
	if maxPing == 0 {
		maxPing = 1
	}
	height := 10
	for level := height; level > 0; level-- {
		threshold := maxPing * float64(level) / float64(height)
		fmt.Printf("%3.0fms ", threshold)
		for i := 0; i < len(pings) && i < 60; i++ {
			if pings[i] >= threshold {
				fmt.Print("█")
			} else {
				fmt.Print(" ")
			}
		}
		fmt.Println()
	}
	fmt.Print("     ")
	for i := 0; i < len(pings) && i < 60; i++ {
		fmt.Print(i % 10)
	}
	fmt.Println()
}

func main() {
	fmt.Println("Нажмите Ctrl+C для выхода.")
	ticker := time.NewTicker(time.Duration(INTERVAL) * time.Second)
	defer ticker.Stop()
	sig := make(chan os.Signal, 1)
	go func() {
		<-sig
		fmt.Println("\nВыход...")
		os.Exit(0)
	}()

	for range ticker.C {
		p := ping()
		mu.Lock()
		pings = append(pings, p)
		if len(pings) > MAX_POINTS {
			pings = pings[1:]
		}
		mu.Unlock()
		updateStats()
		drawGraph()
	}
}
