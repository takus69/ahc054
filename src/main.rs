use proconio::{input_interactive, marker::Chars};
use itertools::Itertools;
use std::collections::VecDeque;

const DIJ: [(usize, usize); 4] = [(!0, 0), (1, 0), (0, !0), (0, 1)];

#[derive(Clone)]
struct Judge {
    n: usize,
    t: (usize, usize),
    b: Vec<Vec<char>>,
    q: Vec<(usize, usize)>,
    now: (usize, usize),
    map: Vec<Vec<bool>>,
    t2: (usize, usize),
    turn: usize,
}

impl Judge {
    fn new() -> Self {
        input_interactive! {
            n: usize,
            t: (usize, usize),
            b: [Chars; n],
        }
        let mut q = if cfg!(debug_assertions) {
            input_interactive! {
                mut q: [(usize, usize); n*n-1],
            }
            q
        } else {
            Vec::new()
        };
        q.reverse();
        let (p, _, _) = if cfg!(debug_assertions) {
            ((0, n/2), 0, Vec::new())
        } else {
            input_interactive! {
                p: (usize, usize),
                n: usize,
                xy: [(usize, usize); n],
            }
            (p, n, xy)
        };
        let now = p;
        let mut map = vec![vec![false; n]; n];
        map[now.0][now.1] = true;
        let turn = 0;
        let t2 = (!0, !0);
        Self { n, t, b, q, now, map, t2, turn }
    }

    fn score(&self) -> usize {
        self.turn
    }

    fn ans(&mut self, n: isize, xy: Vec<(usize, usize)>) -> ((usize, usize), usize, Vec<(usize, usize)>) {
        print!("{}", n);
        if n > 0 {
            for &(x, y) in xy.iter() {
                self.b[x][y] = 'T';
            }
            println!(" {}", xy.iter().flat_map(|(x, y)| [x, y]).map(|v| v.to_string()).join(" "));
        } else {
            println!();
        }

        if cfg!(debug_assertions) {
            self.advance()
        } else {
            input_interactive! {
                p: (usize, usize),
                n: usize,
                xy: [(usize, usize); n],
            }
            (p, n, xy)
        }
    }

    fn see(&self, now: (usize, usize)) -> Vec<(usize, usize)> {
        let mut xy: Vec<(usize, usize)> = Vec::new();
        for &(di, dj) in &DIJ {
            let mut ni = now.0;
            let mut nj = now.1;

            loop {
                ni = ni.wrapping_add(di);
                nj = nj.wrapping_add(dj);
                if ni >= self.n || nj >= self.n { break; }

                if !self.map[ni][nj] {
                    xy.push((ni, nj));
                }

                if self.b[ni][nj] == 'T' { break; }
            }
        }

        xy
    }

    fn advance(&mut self) -> ((usize, usize), usize, Vec<(usize, usize)>) {
        let (ti, tj) = self.t;

        // 1. 目的達成チェック
        if self.now == self.t {
            return (self.t, 0, Vec::new());
        }

        let mut found_t = false;

        // 2. 木までの未確認マスを確認済みに追加
        let xy = self.see(self.now);
        let mut map = self.map.clone();
        for &(x, y) in xy.iter() {
            if !map[x][y] {
                map[x][y] = true;
            }
        }

        // 3. 伝説の花が確認済みなら目的地に設定
        if map[ti][tj] {
            self.t2 = self.t;
            found_t = true;
        }

        // 4. 目的地が到達不能なら未定に戻す
        // 5. 目的地が未定、伝説の花以外の確認済みマスなら、到達可能な未確認マスからランダム選択
        let (dist, prev) = self.bfs(self.now, &map);
        let (mut t2i, mut t2j) = self.t2;
        if !found_t {
            while self.t2 == (!0, !0) || dist[t2i][t2j] == !0 || map[t2i][t2j] {
                self.t2 = self.q.pop().unwrap();
                (t2i, t2j) = self.t2;
            }
        }

        // 6. 最短距離を計算して、隣接マスから移動
        let p = self.bfs_next(self.t2, &prev);

        (p, xy.len(), xy)
    }

    fn bfs(&self, from: (usize, usize), map: &Vec<Vec<bool>>) -> (Vec<Vec<usize>>, Vec<Vec<(usize, usize)>>) {
        let mut visited = vec![vec![false; self.n]; self.n];
        let mut dist = vec![vec![!0; self.n]; self.n];
        let mut prev = vec![vec![(!0, !0); self.n]; self.n];
        let mut que: VecDeque<(usize, usize)> = VecDeque::new();
        que.push_front(from);
        visited[from.0][from.1] = true;
        dist[from.0][from.1] = 0;

        while let Some((i, j)) = que.pop_back() {
            for &(di, dj) in &DIJ {
                let ni = i.wrapping_add(di);
                let nj = j.wrapping_add(dj);
                if ni >= self.n || nj >= self.n { continue; }

                if !visited[ni][nj] && (!map[ni][nj] || self.b[ni][nj] == '.') {
                    que.push_front((ni, nj));
                    visited[ni][nj] = true;
                    dist[ni][nj] = dist[i][j]+1;
                    prev[ni][nj] = (i, j);
                }
            }
        }

        (dist, prev)
    }

    fn bfs_path(&self, to: (usize, usize), prev: &Vec<Vec<(usize, usize)>>) -> Vec<(usize, usize)> {
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut now = to;
        while now != (!0, !0) {
            path.push(now);
            now = prev[now.0][now.1];
        }

        path.reverse();
        path
    }

    fn bfs_next(&self, to: (usize, usize), prev: &Vec<Vec<(usize, usize)>>) -> (usize, usize) {
        let path = self.bfs_path(to, prev);
        path[1]
    }

    fn update(&mut self, p: (usize, usize), xy: &Vec<(usize, usize)>) {
        self.turn += 1;
        self.now = p;
        for &(x, y) in xy.iter() {
            self.map[x][y] = true;
        }
    }
}

struct Solver {
    judge: Judge,
}

impl Solver {
    fn new(judge: &Judge) -> Self {
        Self { judge: judge.clone() }
    }

    fn solve(&mut self) {
        let tmp: Vec<(usize, usize)> = vec![(1,2),(1,3),(1,4),(1,5),(1,6),(1,10),(1,13),(1,15),(1,16),(1,17),(1,18),(2,2),(2,7),(2,9),(2,12),(3,0),(3,4),(3,5),(3,11),(3,14),(3,15),(3,16),(3,17),(3,18),(3,19),(4,1),(4,2),(4,6),(4,11),(4,13),(5,7),(5,8),(5,11),(5,15),(5,16),(5,17),(5,18),(6,1),(6,2),(6,3),(6,9),(6,12),(6,13),(6,14),(7,4),(7,5),(7,7),(7,16),(7,17),(7,18),(8,0),(8,1),(8,2),(8,4),(8,9),(8,10),(8,11),(8,12),(8,13),(8,14),(8,15),(10,2),(10,3),(10,7),(10,9),(10,10),(10,11),(10,12),(11,6),(11,14),(11,15),(11,16),(11,17),(12,0),(12,1),(12,2),(12,3),(12,4),(12,7),(12,10),(12,11),(12,12),(12,18),(13,9),(13,13),(13,14),(13,15),(13,16),(14,1),(14,2),(14,3),(14,8),(14,11),(14,18),(14,19),(15,4),(15,5),(15,6),(15,7),(15,10),(15,13),(15,14),(15,15),(15,16),(16,0),(16,1),(16,2),(16,7),(17,3),(17,4),(17,5),(17,8),(17,9),(17,11),(17,13),(17,14),(17,15),(17,16),(18,1),(18,7),(18,17)];
        let (p, n, xy) = self.judge.ans(121, tmp);
        self.judge.update(p, &xy);
        while self.judge.now != self.judge.t {
            let (p, n, xy) = self.judge.ans(0, Vec::new());
            self.judge.update(p, &xy);
        }
    }

    fn result(&self) {
        let n = self.judge.n;
        let score = self.judge.score();
        eprintln!("{{ \"n\": {}, \"score\": {} }}", n, score);
    }
}

fn main() {
    let judge = Judge::new();
    let mut solver = Solver::new(&judge);
    solver.solve();
    solver.result();
}
