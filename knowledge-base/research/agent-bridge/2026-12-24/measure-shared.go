// shared SYMBOL WORKTREE...: one rust-analyzer, the first worktree at the start, the others added while it runs, the second
// removed at the end. For each step: seconds until quiescent, MiB held by the whole family (RAM and swap), and in which
// worktrees the symbol and its references are.
package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"time"
)

type M = map[string]any

var dirs []string
var in io.Writer
var msgs = make(chan M, 100000)
var id = 0.0
var quiet = false
var last time.Time

func send(m M) {
	m["jsonrpc"] = "2.0"
	b, _ := json.Marshal(m)
	fmt.Fprintf(in, "Content-Length: %d\r\n\r\n%s", len(b), b)
}
func take(m M) {
	if m["method"] != nil && m["id"] != nil {
		send(M{"id": m["id"], "result": nil})
	}
	if m["method"] == "experimental/serverStatus" {
		q := m["params"].(M)["quiescent"] == true
		if q != quiet {
			quiet, last = q, time.Now()
		}
	}
}
func ask(method string, p any) any {
	id++
	me := id
	send(M{"id": me, "method": method, "params": p})
	for m := range msgs {
		if m["id"] == me && m["method"] == nil {
			if m["error"] != nil {
				fmt.Println("  error", m["error"])
			}
			return m["result"]
		}
		take(m)
	}
	return nil
}

// settle waits until quiescent has stood for 2 s; it returns the seconds until it began to stand
func settle(from time.Time) float64 {
	limit := time.After(200 * time.Second)
	for {
		select {
		case m := <-msgs:
			take(m)
		case <-time.After(200 * time.Millisecond):
			if quiet && time.Since(last) > 2*time.Second && time.Since(from) > 3*time.Second {
				return last.Sub(from).Seconds()
			}
		case <-limit:
			return -1
		}
	}
}
func family(p int) []int {
	all := []int{p}
	for i := 0; i < len(all); i++ {
		fs, _ := filepath.Glob(fmt.Sprintf("/proc/%d/task/*/children", all[i]))
		for _, f := range fs {
			b, _ := os.ReadFile(f)
			for _, c := range strings.Fields(string(b)) {
				n, _ := strconv.Atoi(c)
				all = append(all, n)
			}
		}
	}
	return all
}
func held(p int) (t int) {
	for _, q := range family(p) {
		b, _ := os.ReadFile(fmt.Sprintf("/proc/%d/smaps_rollup", q))
		for _, l := range strings.Split(string(b), "\n") {
			f := strings.Fields(l)
			if len(f) > 1 && (f[0] == "Pss:" || f[0] == "SwapPss:") {
				v, _ := strconv.Atoi(f[1])
				t += v
			}
		}
	}
	return t / 1024
}
func where(u string) string {
	for _, d := range dirs {
		if strings.HasPrefix(u, "file://"+d+"/") {
			return filepath.Base(d)
		}
	}
	return "elsewhere"
}
func count(name string) {
	b := time.Now()
	r, _ := ask("workspace/symbol", M{"query": name}).([]any)
	out := []string{}
	for _, s := range r {
		s := s.(M)
		if s["name"] != name {
			continue
		}
		l := s["location"].(M)
		n := map[string]int{}
		refs, _ := ask("textDocument/references", M{"textDocument": M{"uri": l["uri"]}, "position": l["range"].(M)["start"], "context": M{"includeDeclaration": false}}).([]any)
		for _, x := range refs {
			n[where(x.(M)["uri"].(string))]++
		}
		out = append(out, fmt.Sprintf("defined in %s, referred to in %v", where(l["uri"].(string)), n))
	}
	sort.Strings(out)
	fmt.Printf("  %s (%.1f s): %s\n", name, time.Since(b).Seconds(), strings.Join(out, "; "))
}
func folder(d string) M { return M{"uri": "file://" + d, "name": d} }
func main() {
	name := os.Args[1]
	dirs = os.Args[2:]
	cmd := exec.Command("rust-analyzer")
	cmd.Dir = dirs[0]
	in, _ = cmd.StdinPipe()
	out, _ := cmd.StdoutPipe()
	cmd.Start()
	pid := cmd.Process.Pid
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
			var m M
			json.Unmarshal(b, &m)
			msgs <- m
		}
	}()
	step := func(what string, f func()) {
		b := time.Now()
		f()
		s := settle(b)
		fmt.Printf("%s: %.0f s, %d MiB\n", what, s, held(pid))
		count(name)
		fmt.Printf("  after the answers %d MiB\n", held(pid))
	}
	step("start with 1", func() {
		ask("initialize", M{"processId": nil, "rootUri": "file://" + dirs[0], "workspaceFolders": []any{folder(dirs[0])}, "capabilities": M{"workspace": M{"workspaceFolders": true}, "window": M{"workDoneProgress": true}, "experimental": M{"serverStatusNotification": true}}})
		send(M{"method": "initialized", "params": M{}})
	})
	change := func(add, remove []any) {
		send(M{"method": "workspace/didChangeWorkspaceFolders", "params": M{"event": M{"added": add, "removed": remove}}})
	}
	for i, d := range dirs[1:] {
		d := d
		step(fmt.Sprintf("add number %d", i+2), func() { change([]any{folder(d)}, []any{}) })
	}
	if len(dirs) > 1 {
		step("remove number 2", func() { change([]any{}, []any{folder(dirs[1])}) })
	}
	cmd.Process.Kill()
}
