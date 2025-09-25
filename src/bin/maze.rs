use rand::prelude::*;
use rand::seq::SliceRandom;
use std::cmp::{max, min};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
struct Trigger {
    x: usize,
    y: usize,
    v: i32,
    going_x: i32,
    going_y: i32,
    straight: i32,
}

// 4近傍（i32で扱う）
const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn in_field(x: usize, y: usize, dx: i32, dy: i32, w: usize, h: usize) -> bool {
    let nx = x as i32 + dx;
    let ny = y as i32 + dy;
    nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32
}

// 迷路生成：Swiftの writeField と toNext を外部関数に展開
fn write_field(
    x: usize,
    y: usize,
    value: i32,
    going_x: i32,
    going_y: i32,
    straight: i32,
    field: &mut Vec<Vec<i32>>,
    filled: &mut usize,
    triggers: &mut HashSet<Trigger>,
    w: usize,
    h: usize,
    rng: &mut ThreadRng,
) {
    field[y][x] = value;
    *filled -= 1;

    if x == w - 1 && y == h - 1 {
        return;
    }

    triggers.insert(Trigger {
        x,
        y,
        v: value,
        going_x,
        going_y,
        straight,
    });

    to_next(
        x, y, value, going_x, going_y, straight, field, filled, triggers, w, h, rng,
    );
}

fn to_next(
    x: usize,
    y: usize,
    value: i32,
    going_x: i32,
    going_y: i32,
    straight: i32,
    field: &mut Vec<Vec<i32>>,
    filled: &mut usize,
    triggers: &mut HashSet<Trigger>,
    w: usize,
    h: usize,
    rng: &mut ThreadRng,
) {
    // x/y方向の偏り軽減のために順序をランダムに切り替え
    let mut go_dirs_a = vec![(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut go_dirs_b = vec![(0, -1), (0, 1), (-1, 0), (1, 0)];
    go_dirs_a.shuffle(rng);
    go_dirs_b.shuffle(rng);
    let go_dirs = if rng.gen_bool(0.5) {
        &go_dirs_a
    } else {
        &go_dirs_b
    };

    for &(dx, dy) in go_dirs {
        // 2セル先が格子点（偶数・奇数の関係）で、未訪問なら通路を伸ばす
        let dx2 = dx * 2;
        let dy2 = dy * 2;

        if !in_field(x, y, dx, dy, w, h) {
            continue;
        }
        if !in_field(x, y, dx2, dy2, w, h) {
            continue;
        }

        let nx2 = (x as i32 + dx2) as usize;
        let ny2 = (y as i32 + dy2) as usize;

        if field[ny2][nx2] != 0 {
            // 2セル先が既に掘られている → ループ回避のためスキップ
            continue;
        }

        // 直進抑制：同じ方向に連続するほど確率減衰
        if dx == going_x && dy == going_y {
            let go_straight = 1.0 / 3.0_f64.powi(straight);
            if rng.gen::<f64>() >= go_straight {
                continue;
            }
        }

        // 通路を開通する確率
        let seed = 0.33;
        if rng.gen::<f64>() >= seed {
            continue;
        }

        // 中間セル（1セル先）に value+1、2セル先に value+2 を書き込む
        let nx1 = (x as i32 + dx) as usize;
        let ny1 = (y as i32 + dy) as usize;
        field[ny1][nx1] = value + 1;

        let next_straight = if dx == going_x && dy == going_y {
            straight + 1
        } else {
            1
        };

        write_field(
            nx2,
            ny2,
            value + 2,
            dx,
            dy,
            next_straight,
            field,
            filled,
            triggers,
            w,
            h,
            rng,
        );
    }
}

// 迷路評価（Swiftの evaluateField の忠実移植）
fn evaluate_field(field: &Vec<Vec<i32>>, w: usize, h: usize, print_on: bool) -> f64 {
    // 解（ST→GLの復元）
    let mut answer: Vec<(usize, usize)> = Vec::new();
    let mut x = w - 1;
    let mut y = h - 1;

    loop {
        answer.push((x, y));
        if x == 0 && y == 0 {
            break;
        }
        for &(dy, dx) in &DIRS {
            if !in_field(x, y, dx, dy, w, h) {
                continue;
            }
            let nx = (x as i32 + dx) as usize;
            let ny = (y as i32 + dy) as usize;
            if field[ny][nx] == field[y][x] - 1 {
                x = nx;
                y = ny;
                break;
            }
        }
    }
    answer.reverse();

    // 曲がり回数の計算（2ステップ間隔で直進判定）
    fn check_turn(answer: &[(usize, usize)]) -> i32 {
        let mut turns = 0;
        // Swiftの stride(from: 1, through: count - 4, by: 2) に対応
        let mut pos = 1;
        while pos <= answer.len().saturating_sub(4) {
            let (x0, y0) = answer[pos];
            let (x2, y2) = answer[pos + 2];
            if (x0 as i32 - x2 as i32).abs() == 2 || (y0 as i32 - y2 as i32).abs() == 2 {
                // まっすぐ
            } else {
                turns += 1;
            }
            pos += 2;
        }
        turns
    }

    // 解上の分岐（選択肢）数の算出
    fn check_choice_in_answer(answer: &[(usize, usize)], field: &Vec<Vec<i32>>, w: usize, h: usize) -> i32 {
        let mut choices = 0;
        let mut pos = 0;
        while pos <= answer.len().saturating_sub(3) {
            let (x, y) = answer[pos];
            let mut in_choices = 0;
            for &(dx, dy) in &DIRS {
                if !in_field(x, y, dx, dy, w, h) {
                    continue;
                }
                let nx = (x as i32 + dx) as usize;
                let ny = (y as i32 + dy) as usize;
                if field[ny][nx] != 0 {
                    in_choices += 1;
                }
            }
            if pos == 0 {
                choices += in_choices - 1;
            } else {
                choices += in_choices - 2;
            }
            pos += 2;
        }
        choices
    }

    // 枝（不正解ルート）の評価：再帰
    fn check_side_road(
        x: usize,
        y: usize,
        exclude: &[(i32, i32)],
        field: &Vec<Vec<i32>>,
        w: usize,
        h: usize,
    ) -> f64 {
        let mut result = 0.0;
        let mut choice: Vec<f64> = Vec::new();

        'search: for &(dx, dy) in &DIRS {
            for &(ex, ey) in exclude {
                if dx == ex && dy == ey {
                    continue 'search;
                }
            }
            if !in_field(x, y, dx, dy, w, h) {
                continue;
            }
            let nx1 = (x as i32 + dx) as usize;
            let ny1 = (y as i32 + dy) as usize;
            if field[ny1][nx1] == 0 {
                continue;
            }
            // 2セル先へ進む
            let nx2 = (x as i32 + dx + dx) as usize;
            let ny2 = (y as i32 + dy + dy) as usize;
            let sub = check_side_road(nx2, ny2, &[(-dx, -dy)], field, w, h) + 2.0;
            choice.push(sub);
        }

        let branch_bonus = 1.0 / 12.0;
        match choice.len() {
            0 => {}
            1 => {
                result = choice[0];
            }
            2 => {
                result = (choice[0] + choice[1])
                    * (choice[0] * choice[1]).powf(branch_bonus);
            }
            3 => {
                result = (choice[0] + choice[1] + choice[2])
                    * (choice[0] * choice[1] * choice[2]).powf(branch_bonus);
            }
            _ => {}
        }
        result
    }

    fn check_side_roads(
        answer: &[(usize, usize)],
        field: &Vec<Vec<i32>>,
        w: usize,
        h: usize,
    ) -> f64 {
        let mut sr: Vec<f64> = Vec::new();
        let mut i = 0;
        while i <= answer.len().saturating_sub(3) {
            let (x, y) = answer[i];
            let mut exclude: Vec<(i32, i32)> = Vec::new();
            if i != 0 {
                let (px, py) = answer[i - 1];
                exclude.push(((px as i32 - x as i32), (py as i32 - y as i32)));
            }
            let (nx, ny) = answer[i + 1];
            exclude.push(((nx as i32 - x as i32), (ny as i32 - y as i32)));
            let value = check_side_road(x, y, &exclude, field, w, h)
                * ((field[h - 1][w - 1] - field[y][x]) as f64 / field[h - 1][w - 1] as f64);
            if value > 0.0 {
                sr.push(value);
            }
            i += 2;
        }
        sr.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let length = min(sr.len(), min((w + h) / 6, 8));
        let mut ret = 1.0;
        for i in 0..length {
            ret *= sr[i];
        }
        ret
    }

    let answer_length = field[h - 1][w - 1] as f64 / (h + w - 1) as f64;
    let turn_count = check_turn(&answer) as f64 / (h + w - 1) as f64;
    let choice_count = check_choice_in_answer(&answer, field, w, h) as f64 / (h + w - 1) as f64;

    let mut value_source = vec![
        vec![answer_length, 1.1, 1.3, 0.0],
        vec![turn_count, 0.1, 0.3, 0.0],
        vec![choice_count, 0.1, 0.25, 0.0],
    ];

    let mut value = 1.0;
    for i in 0..3 {
        let source1 = value_source[i][0] - value_source[i][1];
        let source = if source1 > 0.0 {
            let source2 = source1 / (value_source[i][2] - value_source[i][1]);
            source2 / (source2 + 1.0)
        } else {
            0.0
        };
        value_source[i][3] = source;
        value *= source;
    }

    let side_roads = check_side_roads(&answer, field, w, h);
    value *= side_roads;

    if print_on {
        print_field(field, w, h);
        println!("length   {}  {:.4}", field[h - 1][w - 1], value_source[0][3]);
        println!("turn     {}  {:.4}", check_turn(&answer), value_source[1][3]);
        println!(
            "choice   {}  {:.4}",
            check_choice_in_answer(&answer, field, w, h),
            value_source[2][3]
        );
        println!("sideRoads {:.6}", side_roads);
        println!("total     {:.6}\n", value);
    }

    value
}

// 可視化（同等のレイアウト）
fn print_field(f: &Vec<Vec<i32>>, w: usize, h: usize) {
    if f.is_empty() {
        println!("Empty Field");
        return;
    }
    for _ in 0..=f[0].len() + 1 {
        print!("##");
    }
    println!();

    for i in 0..f.len() {
        print!("##");
        for j in 0..f[i].len() {
            if i == 0 && j == 0 {
                print!("ST");
            } else if i == h - 1 && j == w - 1 {
                print!("GL");
            } else {
                if f[i][j] == 0 {
                    print!("##");
                } else {
                    print!("  ");
                }
            }
        }
        println!("##");
    }
    for _ in 0..=f[0].len() + 1 {
        print!("##");
    }
    println!();
}

fn print_field_n(f: &Vec<Vec<i32>>) {
    for i in 0..f.len() {
        for j in 0..f[i].len() {
            if f[i][j] == 0 {
                print!("  ");
            } else if f[i][j] == -1 {
                print!("-1");
            } else {
                print!("{:02}", f[i][j]);
            }
            print!(" ");
        }
        println!();
    }
    println!();
}

fn main() {
    let mut rng = thread_rng();

    let mut best_field: Vec<Vec<i32>> = Vec::new();
    let mut best_value: f64 = -1.0;

    for i in 0..=6 {
        let w = 9 + i * 4;
        let h = 9 + i * 4;

        assert!(w >= 7, "wが小さすぎます");
        assert!(h >= 7, "hが小さすぎます");

        best_value = -1.0;

        // 複数回生成してベストを採用
        for _rep in 1..=w * h {
            let mut field = vec![vec![0_i32; w]; h];
            // 通路にすべきセル数（奇数グリッドの交点数に相当）
            let mut filled: usize = ((h + 1) / 2) * ((w + 1) / 2);
            let mut triggers: HashSet<Trigger> = HashSet::new();

            write_field(
                0, 0, 1, 0, 0, 0, &mut field, &mut filled, &mut triggers, w, h, &mut rng,
            );

            // まだ掘るべき交点が残っていれば、トリガーから伸ばす
            while filled > 0 {
                // leastT の初期化（大きめの値を仮置き）
                let mut least_t = Trigger {
                    x: w * 2,
                    y: h * 2,
                    v: 0,
                    going_x: 0,
                    going_y: 0,
                    straight: 0,
                };

                let times = min(triggers.len(), 5);
                let mut counter = 0;

                // Set からランダムにピック（存在しない場合は抜ける）
                while counter < times {
                    if triggers.is_empty() {
                        break;
                    }
                    // Swiftの randomElement 相当
                    let idx = rng.gen_range(0..triggers.len());
                    let t = *triggers.iter().nth(idx).unwrap();

                    // このトリガーから2セル先に未訪問があるかチェック
                    let mut exe = false;
                    for &(dx, dy) in &DIRS {
                        let dx2 = dx * 2;
                        let dy2 = dy * 2;
                        if !in_field(t.x, t.y, dx2, dy2, w, h) {
                            continue;
                        }
                        let nx2 = (t.x as i32 + dx2) as usize;
                        let ny2 = (t.y as i32 + dy2) as usize;
                        if field[ny2][nx2] == 0 {
                            exe = true;
                            break;
                        }
                    }

                    if exe {
                        let jitter = rng.gen_range(-((w + h) as i32) / 3..=((w + h) as i32) / 3);
                        if (t.x as i32 + t.y as i32 + jitter) < (least_t.x as i32 + least_t.y as i32) {
                            least_t = t;
                        }
                        counter += 1;
                    } else {
                        triggers.remove(&t);
                    }
                }

                to_next(
                    least_t.x,
                    least_t.y,
                    least_t.v,
                    least_t.going_x,
                    least_t.going_y,
                    least_t.straight,
                    &mut field,
                    &mut filled,
                    &mut triggers,
                    w,
                    h,
                    &mut rng,
                );
            }

            let value = evaluate_field(&field, w, h, false);
            if value > best_value {
                best_value = value;
                best_field = field;
            }
        }

        let _ = evaluate_field(&best_field, w, h, true);
    }
}
