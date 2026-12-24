// measure FOLDER...: one rust-analyzer with these workspace folders: seconds until ready, memory held, and the symbols of a name
package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"os/exec"
	"strconv"
	"strings"
	"time"
)

func main() {
	name, dirs := os.Args[1], os.Args[2:]
	cmd := exec.Command("nice", "-n", "40", "rust-analyzer")
	cmd.Dir = dirs[0]
	in, _ := cmd.StdinPipe()
	out, _ := cmd.StdoutPipe()
	cmd.Start()
	send := func(m map[string]any) {
		m["jsonrpc"] = "2.0"
		b, _ := json.Marshal(m)
		fmt.Fprintf(in, "Content-Length: %d\r\n\r\n%s", len(b), b)
	}
	folders := []any{}
	for _, d := range dirs {
		folders = append(folders, map[string]any{"uri": "file://" + d, "name": d})
	}
	msgs := make(chan map[string]any, 1000)
	go func() {
		r := bufio.NewReader(out)
		for {
			n := 0
			for {
				l, e := r.ReadString('\n')
				if e != nil {
					close(msgs)
					return
				}
				l = strings.TrimSpace(l)
				if l == "" {
					break
				}
				if v, ok := strings.CutPrefix(l, "Content-Length: "); ok {
					n, _ = strconv.Atoi(v)
				}
			}
			b := make([]byte, n)
			io.ReadFull(r, b)
			var m map[string]any
			json.Unmarshal(b, &m)
			msgs <- m
		}
	}()
	start := time.Now()
	send(map[string]any{"id": 1, "method": "initialize", "params": map[string]any{"processId": nil, "rootUri": folders[0].(map[string]any)["uri"], "workspaceFolders": folders, "capabilities": map[string]any{"workspace": map[string]any{"workspaceFolders": true}, "experimental": map[string]any{"serverStatusNotification": true}}}})
	limit := time.After(280 * time.Second)
	held := func() int {
		b, _ := os.ReadFile(fmt.Sprintf("/proc/%d/smaps_rollup", cmd.Process.Pid))
		t := 0
		for _, l := range strings.Split(string(b), "\n") {
			f := strings.Fields(l)
			if len(f) > 1 && (f[0] == "Pss:" || f[0] == "SwapPss:") {
				v, _ := strconv.Atoi(f[1])
				t += v
			}
		}
		return t / 1024
	}
	for {
		select {
		case <-limit:
			fmt.Println("not ready in 280 s; held", held(), "MiB")
			cmd.Process.Kill()
			return
		case m, ok := <-msgs:
			if !ok {
				fmt.Println("ended")
				return
			}
			if m["id"] == float64(1) && m["method"] == nil {
				send(map[string]any{"method": "initialized", "params": map[string]any{}})
				continue
			}
			if m["method"] != nil && m["id"] != nil {
				send(map[string]any{"id": m["id"], "result": nil})
				continue
			}
			if m["method"] == "experimental/serverStatus" {
				p := m["params"].(map[string]any)
				if p["quiescent"] == true {
					fmt.Printf("%d folders: ready after %.0f s, %d MiB, health %v\n", len(dirs), time.Since(start).Seconds(), held(), p["health"])
					send(map[string]any{"id": 2, "method": "workspace/symbol", "params": map[string]any{"query": name}})
				}
			}
			if m["id"] == float64(2) {
				n := map[string]int{}
				l, _ := m["result"].([]any)
				for _, s := range l {
					s := s.(map[string]any)
					if s["name"] == name {
						u := s["location"].(map[string]any)["uri"].(string)
						for _, d := range dirs {
							if strings.HasPrefix(u, "file://"+d+"/") {
								n[d[strings.LastIndex(d, "/")+1:]]++
							}
						}
					}
				}
				fmt.Printf("  %s in: %v; held after the answer %d MiB\n", name, n, held())
				cmd.Process.Kill()
				return
			}
		}
	}
}
