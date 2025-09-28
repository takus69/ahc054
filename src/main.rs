use proconio::{input_interactive, marker::Chars};
use itertools::Itertools;
use std::collections::VecDeque;
use rand::{SeedableRng, Rng};
use rand::seq::SliceRandom;
use rand::rngs::StdRng;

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

    fn see(&self) -> Vec<(usize, usize)> {
        let mut xy: Vec<(usize, usize)> = Vec::new();
        for &(di, dj) in &DIJ {
            let mut ni = self.now.0;
            let mut nj = self.now.1;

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
        let xy = self.see();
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
        let mut rng = StdRng::seed_from_u64(0);
        let treants = generate_maze(self.judge.now, self.judge.t, &self.judge.b, &mut rng);
        let (p, n, xy) = self.judge.ans(treants.len() as isize, treants);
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

fn init_maze(from: (usize, usize), to: (usize, usize), b: &Vec<Vec<char>>, rng: &mut StdRng) -> (Vec<Vec<char>>, Vec<Vec<bool>>, Vec<(usize, usize)>) {
    let (h, w) = (b.len(), b[0].len());
    let (ni, nj) = from;
    let (ti, tj) = to;
    let mut b2 = b.clone();
    let mut confirm: Vec<Vec<bool>> = vec![vec![false; w]; h];
    let mut trees: Vec<(usize, usize)> = Vec::new();

    let si = 1;
    let sj = if nj%2==0 { 1 } else { 0 };
    confirm[ni][nj] = true;
    for i in 0..h {
        for j in 0..w {
            if b2[i][j] == 'T' { confirm[i][j] = true; }
        }
    }
    for i in (si..h).step_by(2) {
        for j in (sj..w).step_by(2) {
            if confirm[i][j] || (i, j) == to { continue; }
            confirm[i][j] = true;
            b2[i][j] = 'T';
            trees.push((i, j));
        }
    }
    let (dist, prev) = bfs(from, &b2);
    if dist[ti][tj] == !0 {
        b2 = b.clone();
        confirm = vec![vec![false; w]; h];
        trees = Vec::new();
    }
    
    (b2, confirm, trees)
}

fn generate_maze(from: (usize, usize), to: (usize, usize), b: &Vec<Vec<char>>, rng: &mut StdRng) -> Vec<(usize, usize)> {
    let (h, w) = (b.len(), b[0].len());
    let (ni, nj) = from;
    let (ti, tj) = to;

    // 初期化
    let (mut b2, mut confirm, mut trees) = init_maze(from, to, b, rng);
    if trees.is_empty() { return Vec::new(); }
    let mut que: VecDeque<((usize, usize), (usize, usize), i32)> = VecDeque::new();
    que.push_front((from, (0, 0), 0));
    eprintln!("after init trees: {}, que: {}", trees.len(), que.len());

    // 迷路生成
    to_next((ni, nj), (0, 0), 0, &b2, &mut confirm, &mut que, rng);
    confirm[ti][tj] = true;
    
    for i in 0..h {
        for j in 0..w {
            if b2[i][j] != 'T' && !confirm[i][j] {
                b2[i][j] = 'T';
                trees.push((i, j));
            }
        }
    }
    eprintln!("after generate trees: {}, que: {}", trees.len(), que.len());
    for bi in b2.iter() {
        eprintln!("{}", bi.iter().join(""));
    }

    let (dist, prev) = bfs(from, &b2);
    if dist[ti][tj] == !0 { return Vec::new(); }  // 生成した迷路がゴール到達できない場合は終了

    trees
}

fn to_next(now: (usize, usize), dir: (usize, usize), straight: i32, b: &Vec<Vec<char>>, confirm: &mut Vec<Vec<bool>>, que: &mut VecDeque<((usize, usize), (usize, usize), i32)>, rng: &mut StdRng) {
    let (h, w) = (b.len(), b[0].len());
    
    while let Some((now, dir, straight)) = que.pop_back() {
        let (ni, nj) = now;
        let mut dirs = DIJ.to_vec();
        let mut que_flg = false;
        dirs.shuffle(rng);
        for (di, dj) in dirs {
            let ni1 = ni.wrapping_add(di);
            let nj1 = nj.wrapping_add(dj);
            if ni1 >= h || nj1 >= w { continue; }
            if b[ni1][nj1] == 'T' { continue; }
            let ni2 = ni1.wrapping_add(di);
            let nj2 = nj1.wrapping_add(dj);
            if ni2 >= h || nj2 >= w { continue; }
            if b[ni2][nj2] == 'T' { continue; }

            if confirm[ni2][nj2] { continue; };  // ループ回避
            que_flg = true;

            // 直進抑制
            if dir == (di, dj) {
                let accept_rate = 1.0 / 3.0_f64.powi(straight);
                if rng.gen::<f64>() >= accept_rate { continue; }
            }

            // 迷路を掘る確率
            if rng.gen::<f64>() >= 0.5 { continue; }

            // 迷路を掘る
            confirm[ni1][nj1] = true;
            confirm[ni2][nj2] = true;

            let straight = if dir == (di, dj) {
                straight+1
            } else {
                0
            };
            que.push_front(((ni2, nj2), (di, dj), straight));
        }
        // 次のほほ経路を掘る
        // to_next((ni2, nj2), (di, dj), straight, b, confirm, que, rng);
        if que_flg { que.push_front((now, dir, straight)); }
    }

    // while let Some((now, dir, straight)) = que.pop_back() {
    //     eprintln!("que: (ni, nj)=({}, {}), {}", ni, nj, que.len());
    //     to_next(now, dir, straight, b, confirm, que, rng);
    // }
}

fn bfs(from: (usize, usize), b: &Vec<Vec<char>>) -> (Vec<Vec<usize>>, Vec<Vec<(usize, usize)>>) {
    let (h, w) = (b.len() , b[0].len());
    let mut visited = vec![vec![false; w]; h];
    let mut dist = vec![vec![!0; w]; h];
    let mut prev = vec![vec![(!0, !0); w]; h];
    let mut que: VecDeque<(usize, usize)> = VecDeque::new();
    que.push_front(from);
    visited[from.0][from.1] = true;
    dist[from.0][from.1] = 0;

    while let Some((i, j)) = que.pop_back() {
        for &(di, dj) in &DIJ {
            let ni = i.wrapping_add(di);
            let nj = j.wrapping_add(dj);
            if ni >= h || nj >= w { continue; }

            if !visited[ni][nj] && b[ni][nj] == '.' {
                que.push_front((ni, nj));
                visited[ni][nj] = true;
                dist[ni][nj] = dist[i][j]+1;
                prev[ni][nj] = (i, j);
            }
        }
    }

    (dist, prev)
}

fn main() {
    let judge = Judge::new();
    let mut solver = Solver::new(&judge);
    solver.solve();
    solver.result();
}
