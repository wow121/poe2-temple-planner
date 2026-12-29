//! 按目标打分，用束搜索找出手牌的摆法。
use crate::rules::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    Money,
    Atziri,
    Loot,
    Xp,
}

impl Goal {
    pub const ALL: [Goal; 4] = [Goal::Money, Goal::Atziri, Goal::Loot, Goal::Xp];

    /// 工作台价值：升到 3 级才值钱，比例参考 2026-12 国际服的产物价格。
    fn bench(self, k: u8) -> f64 {
        match (self, k) {
            (Goal::Money, CORRUPT) => 2.2,
            (Goal::Money, ALTAR) => 1.5,
            (Goal::Money, SMITHY | VAULT) => 1.2,
            (Goal::Money, ALCHEMY) => 0.85,
            (Goal::Money, THAUM) => 0.5,
            (Goal::Money, SURGEON) => 0.25,
            (Goal::Atziri, CORRUPT) => 0.6,
            (Goal::Atziri, ALTAR | SMITHY | VAULT) => 0.4,
            (Goal::Atziri, ALCHEMY) => 0.3,
            (Goal::Atziri, THAUM) => 0.2,
            (Goal::Loot, CORRUPT) => 0.3,
            (Goal::Loot, ALTAR | SMITHY | ALCHEMY) => 0.2,
            _ => 0.0,
        }
    }

    /// 房间词缀每 1% 值多少分。
    fn stat(self, k: u8) -> f64 {
        match (self, k) {
            (Goal::Money, GARRISON) => 0.04,
            (Goal::Money, ALCHEMY | LEGION) => 0.03,
            (Goal::Money, COMMANDER | ARMOURY | CORRUPT) => 0.02,
            (Goal::Loot, GARRISON) => 0.3,
            (Goal::Loot, ALCHEMY | VAULT) => 0.2,
            (Goal::Loot, LEGION) => 0.18,
            (Goal::Loot, COMMANDER) => 0.14,
            (Goal::Loot, CORRUPT) => 0.12,
            (Goal::Loot, ARMOURY | STEEL) => 0.1,
            (Goal::Loot, ALTAR) => 0.06,
            (Goal::Loot, SMITHY) => 0.04,
            (Goal::Loot, GENERATOR | SURGEON) => 0.03,
            (Goal::Loot, SYNTH) => 0.02,
            (Goal::Xp, SYNTH | GARRISON) => 0.35,
            (Goal::Xp, STEEL) => 0.15,
            (Goal::Xp, LEGION) => 0.1,
            (Goal::Xp, COMMANDER | ARMOURY) => 0.05,
            _ => 0.0,
        }
    }
}

/// 1 到 4 级的词缀数值（%）。
fn percent(k: u8, tier: u8) -> f64 {
    let row: [u8; 4] = match k {
        GARRISON => [8, 12, 16, 20],
        COMMANDER | ARMOURY | CORRUPT | ALCHEMY | GENERATOR => [10, 25, 35, 40],
        LEGION | STEEL => [0, 25, 35, 40],
        SMITHY | ALTAR => [15, 30, 45, 50],
        SYNTH | SURGEON => [10, 20, 30, 35],
        VAULT => [25; 4],
        _ => [0; 4],
    };
    f64::from(row[usize::from(tier.clamp(1, 4)) - 1])
}

fn boosts(k: u8) -> &'static [u8] {
    match k {
        GOLEM => &[GARRISON, COMMANDER, ARMOURY, SMITHY, LEGION],
        SPYMASTER => &[GENERATOR, SYNTH, SURGEON, STEEL, ALCHEMY],
        THAUM => &[CORRUPT, VAULT, ALTAR],
        _ => &[],
    }
}

/// 要靠相邻房间才能升级的种类，没满级时给它旁边的空位记一点分。
fn needs_neighbours(k: u8) -> bool {
    matches!(
        k,
        CORRUPT | ALCHEMY | SMITHY | ARMOURY | GARRISON | SYNTH | THAUM | COMMANDER
    )
}

const BENCH_BY_TIER: [f64; 5] = [0.0, 1.0, 2.6, 8.0, 8.5];
const BOOST_BY_TIER: [f64; 5] = [0.0, 0.08, 0.15, 0.22, 0.25];
const ROUTE_WEIGHT: f64 = 14.0;
const PLACED_BONUS: f64 = 0.3;

pub fn score(b: &Board, floor: &Board, goal: Goal) -> f64 {
    let Analysis {
        kinds,
        tiers,
        reach,
    } = analyse(b, floor);
    let mut boost = [0.0f64; KINDS];
    for i in 0..N {
        if reach[i] {
            for &x in boosts(kinds[i]) {
                boost[x as usize] += BOOST_BY_TIER[usize::from(tiers[i].min(4))];
            }
        }
    }
    let mut s = 0.0;
    let mut slots = 0;
    let mut dim = [1.0f64; KINDS];
    for i in 0..N {
        let k = kinds[i];
        if k == EMPTY {
            slots += usize::from(neighbours(i).any(|j| reach[j] && kinds[j] == PATH));
            continue;
        }
        let tier = tiers[i];
        if !reach[i] || tier == 0 {
            continue;
        }
        let ku = k as usize;
        let (bench, stat) = (goal.bench(k), goal.stat(k));
        let by_tier = if k == VAULT {
            5.0
        } else {
            BENCH_BY_TIER[usize::from(tier.min(4))]
        };
        s +=
            bench * by_tier * dim[ku] + stat * percent(k, tier) * (1.0 + boost[ku]) * dim[ku] + 0.2;
        dim[ku] *= 0.94;
        if tier < 3 && needs_neighbours(k) {
            let open = neighbours(i).filter(|&j| b[j] == EMPTY).count();
            s += (bench * 1.2 + stat * 4.0) * open.min(usize::from(3 - tier)) as f64 / 2.0;
        }
    }
    s += slots.min(14) as f64 * 0.12;
    if goal == Goal::Atziri {
        let gap = |a, z| f64::from(missing_paths(&kinds, a, z));
        let to_queen = gap(ENTRANCE, ATZIRI_CELL);
        let find = |k| b.iter().position(|&x| x == k);
        let d = if let Some(key) = find(ACCESS) {
            gap(ENTRANCE, key) + to_queen.min(gap(key, ATZIRI_CELL))
        } else if let Some(a) = find(ARCHITECT) {
            gap(ENTRANCE, a) + 0.3 * to_queen
        } else {
            to_queen
        };
        s -= ROUTE_WEIGHT * d;
    }
    s
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Place { card: u8, cell: usize },
    Upgrade { cell: usize },
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub board: Board,
    pub floor: Board,
    pub left: Vec<u8>,
    pub steps: Vec<Step>,
    pub score: f64,
}

/// 返回最多三套互不雷同的方案，最好的在前。
///
/// 每层按“剩余手牌”分组，各留 `width` 个局面：先放通路的局面当下分低，
/// 分组后不会被先放房间的挤掉。
pub fn solve(
    b: &Board,
    floor: &Board,
    hand: &[u8],
    goal: Goal,
    upgrades: u8,
    width: usize,
) -> Vec<Plan> {
    let mut left: Vec<u8> = hand.iter().copied().filter(|&c| is_card(c)).collect();
    left.sort_unstable();
    let depth = left.len();
    let start = Plan {
        board: *b,
        floor: *floor,
        left,
        steps: vec![],
        score: score(b, floor, goal),
    };
    let mut layer = vec![start.clone()];
    let mut all = vec![start];
    for d in 1..=depth {
        let mut groups: HashMap<Vec<u8>, Vec<Plan>> = HashMap::new();
        let mut seen: HashSet<Board> = HashSet::new();
        for p in &layer {
            let kinds = analyse(&p.board, &p.floor).kinds;
            for n in 0..p.left.len() {
                let card = p.left[n];
                if n > 0 && p.left[n - 1] == card {
                    continue;
                }
                let mut rest = p.left.clone();
                rest.remove(n);
                for cell in 0..N {
                    if !can_place(&p.board, &kinds, card, cell) {
                        continue;
                    }
                    let mut board = p.board;
                    board[cell] = card;
                    if !seen.insert(board) {
                        continue;
                    }
                    let s = score(&board, &p.floor, goal) + PLACED_BONUS * d as f64;
                    let g = groups.entry(rest.clone()).or_default();
                    let at = g.partition_point(|q| q.score >= s);
                    if at >= width {
                        continue;
                    }
                    let mut steps = p.steps.clone();
                    steps.push(Step::Place { card, cell });
                    g.insert(
                        at,
                        Plan {
                            board,
                            floor: p.floor,
                            left: rest.clone(),
                            steps,
                            score: s,
                        },
                    );
                    g.truncate(width);
                }
            }
        }
        layer = groups.into_values().flatten().collect();
        if layer.is_empty() {
            break;
        }
        all.extend(layer.iter().cloned());
    }
    sort_plans(&mut all);
    if upgrades > 0 {
        all.truncate(200);
        for p in &mut all {
            for _ in 0..upgrades {
                if !upgrade_best(p, goal) {
                    break;
                }
            }
        }
        sort_plans(&mut all);
    }
    let mut picked: Vec<Plan> = vec![];
    for p in all {
        let distinct = |q: &Plan| (0..N).filter(|&i| p.board[i] != q.board[i]).count() >= 3;
        if picked.iter().all(distinct) {
            picked.push(p);
            if picked.len() == 3 {
                break;
            }
        }
    }
    picked
}

/// 同分时按棋盘排，保证每次结果一致（HashMap 的遍历顺序不固定）。
fn sort_plans(v: &mut [Plan]) {
    v.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.board.cmp(&b.board))
    });
}

fn upgrade_best(p: &mut Plan, goal: Goal) -> bool {
    let t = analyse(&p.board, &p.floor).tiers;
    let before = score(&p.board, &p.floor, goal);
    let mut best: Option<(f64, usize)> = None;
    for i in 0..N {
        if t[i] == 0 || t[i] >= 3 || p.board[i] == VAULT {
            continue;
        }
        let mut f = p.floor;
        f[i] = t[i] + 1;
        let s = score(&p.board, &f, goal);
        if best.is_none_or(|(b, _)| s > b) {
            best = Some((s, i));
        }
    }
    let Some((s, cell)) = best else { return false };
    p.floor[cell] = t[cell] + 1;
    p.score += s - before;
    p.steps.push(Step::Upgrade { cell });
    true
}

/// 下一轮最有用的三张房间卡，以及该放哪格。
pub fn wishes(b: &Board, floor: &Board, goal: Goal) -> Vec<(u8, usize)> {
    let kinds = analyse(b, floor).kinds;
    let base = score(b, floor, goal);
    let mut out: Vec<(f64, u8, usize)> = vec![];
    for card in GARRISON..=VAULT {
        let mut best: Option<(f64, usize)> = None;
        for cell in (0..N).filter(|&i| can_place(b, &kinds, card, i)) {
            let mut next = *b;
            next[cell] = card;
            let gain = score(&next, floor, goal) - base;
            if gain > best.map_or(0.0, |x| x.0) {
                best = Some((gain, cell));
            }
        }
        out.extend(best.map(|(g, c)| (g, card, c)));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.into_iter().take(3).map(|(_, k, c)| (k, c)).collect()
}

/// 塌掉后损失最大的房间，防坍塌纹章该给它。
pub fn worth_locking(b: &Board, floor: &Board, goal: Goal) -> Option<usize> {
    let kinds = analyse(b, floor).kinds;
    let base = score(b, floor, goal);
    let mut best: Option<(f64, usize)> = None;
    for i in (0..N).filter(|&i| is_card(b[i]) && b[i] != PATH) {
        let (mut nb, mut nf) = (*b, *floor);
        let doors = neighbours(i)
            .filter(|&j| linked(kinds[i], kinds[j]))
            .count();
        nb[i] = if doors > 1 { PATH } else { EMPTY };
        nf[i] = 0;
        let loss = base - score(&nb, &nf, goal);
        if loss > best.map_or(0.5, |x| x.0) {
            best = Some((loss, i));
        }
    }
    best.map(|x| x.1)
}
