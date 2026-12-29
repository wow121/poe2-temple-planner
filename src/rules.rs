//! 棋盘规则：谁能连谁、每间房几级、从入口能走到哪。

pub const N: usize = 81;
/// 入口：底边正中。
pub const ENTRANCE: usize = 76;
/// 阿兹里的殿堂：顶边正中。
pub const ATZIRI_CELL: usize = 4;
pub const MAX_COMPUTED_TIER: u8 = 3;

// 编号和 web/index.html 里 T 的顺序一一对应，改一边必须改另一边。
pub const EMPTY: u8 = 0;
pub const PATH: u8 = 1;
pub const GARRISON: u8 = 2;
pub const COMMANDER: u8 = 3;
pub const ARMOURY: u8 = 4;
pub const SPYMASTER: u8 = 5;
pub const SMITHY: u8 = 6;
pub const GOLEM: u8 = 7;
pub const GENERATOR: u8 = 8;
pub const SYNTH: u8 = 9;
pub const SURGEON: u8 = 10;
pub const THAUM: u8 = 11;
pub const ALTAR: u8 = 12;
pub const CORRUPT: u8 = 13;
pub const ALCHEMY: u8 = 14;
pub const VAULT: u8 = 15;
pub const ARCHITECT: u8 = 16;
pub const ACCESS: u8 = 17;
pub const RESTRICTED: u8 = 18;
pub const ATZIRI: u8 = 19;
pub const BLOCKED: u8 = 20;
/// 护卫间挨密探书房变成的毒蛇亲卫。
pub const LEGION: u8 = 21;
/// 护卫间挨义体研究所变成的钢肤营区。
pub const STEEL: u8 = 22;
pub const KINDS: usize = 23;

pub type Board = [u8; N];

/// 能作为手牌打出的种类。
pub fn is_card(k: u8) -> bool {
    (PATH..=VAULT).contains(&k)
}

pub fn neighbours(i: usize) -> impl Iterator<Item = usize> {
    let (r, c) = (i / 9, i % 9);
    [
        (r > 0).then(|| i.wrapping_sub(9)),
        (c < 8).then_some(i + 1),
        (r < 8).then_some(i + 9),
        (c > 0).then(|| i.wrapping_sub(1)),
    ]
    .into_iter()
    .flatten()
}

fn distance(a: usize, b: usize) -> usize {
    (a / 9).abs_diff(b / 9) + (a % 9).abs_diff(b % 9)
}

/// 两间相邻的房间之间有没有门。
pub fn linked(a: u8, b: u8) -> bool {
    if a == EMPTY || b == EMPTY || a == BLOCKED || b == BLOCKED {
        return false;
    }
    if a == PATH || b == PATH {
        return true;
    }
    matches!(
        (a.min(b), a.max(b)),
        (GARRISON, COMMANDER | ARMOURY | SYNTH | SPYMASTER)
            | (COMMANDER | SYNTH, STEEL)
            | (ARMOURY | SPYMASTER, LEGION)
            | (ARMOURY, SMITHY | ALCHEMY)
            | (SMITHY, GOLEM)
            | (SYNTH, SURGEON)
            | (THAUM, ALTAR | CORRUPT | ALCHEMY)
            | (GENERATOR, THAUM | ALTAR)
            | (ALTAR, CORRUPT)
    )
}

/// 某些房间旁边不能同时接的组合；相同两项表示同类最多一个。
fn limits(k: u8) -> &'static [(u8, u8)] {
    match k {
        GARRISON => &[
            (SPYMASTER, SPYMASTER),
            (SPYMASTER, COMMANDER),
            (ARMOURY, ARMOURY),
            (SYNTH, SYNTH),
            (SYNTH, ARMOURY),
        ],
        CORRUPT => &[(THAUM, THAUM)],
        ARMOURY => &[(ALCHEMY, ALCHEMY)],
        _ => &[],
    }
}

fn count(b: &Board, i: usize, k: u8) -> u8 {
    neighbours(i).filter(|&j| b[j] == k).count() as u8
}

fn conflicts(b: &Board, i: usize) -> bool {
    std::iter::once(i).chain(neighbours(i)).any(|j| {
        limits(b[j]).iter().any(|&(x, y)| {
            if x == y {
                count(b, j, x) > 1
            } else {
                count(b, j, x) > 0 && count(b, j, y) > 0
            }
        })
    })
}

/// `kinds` 是 `analyse` 算出的实际种类（护卫间可能已变身）。
pub fn can_place(b: &Board, kinds: &Board, card: u8, i: usize) -> bool {
    if b[i] != EMPTY || i == ENTRANCE || i == ATZIRI_CELL {
        return false;
    }
    if card == ALTAR && b.contains(&ALTAR) {
        return false;
    }
    if !neighbours(i).any(|j| j != ATZIRI_CELL && linked(card, kinds[j])) {
        return false;
    }
    let mut next = *b;
    next[i] = card;
    !conflicts(&next, i)
}

pub struct Analysis {
    pub kinds: Board,
    pub tiers: [u8; N],
    pub reach: [bool; N],
}

/// `floor` 是玩家手动指定的最低等级，0 表示自动。
pub fn analyse(b: &Board, floor: &Board) -> Analysis {
    let mut kinds = *b;
    let mut t = [0u8; N];
    let on = |i: usize, k: u8| u8::from(count(b, i, k) > 0);
    let at = |k: u8| (0..N).filter(move |&i| b[i] == k);
    let fix = |i: usize, v: u8| v.min(MAX_COMPUTED_TIER).max(floor[i]);
    let copy = |t: &[u8; N], i: usize, k: u8| {
        neighbours(i)
            .filter(|&j| b[j] == k)
            .map(|j| t[j])
            .max()
            .unwrap_or(1)
    };

    // 顺序有讲究：后面的等级依赖前面的。
    for i in at(ALTAR).chain(at(SPYMASTER)) {
        t[i] = fix(i, 1);
    }
    for i in at(VAULT) {
        t[i] = 1;
    }
    for i in at(THAUM) {
        t[i] = fix(i, copy(&t, i, ALTAR));
    }
    for i in at(GENERATOR) {
        t[i] = fix(i, 1 + on(i, THAUM) + on(i, ALTAR));
    }
    let gens: Vec<(usize, usize)> = at(GENERATOR)
        .map(|g| (g, (2 + t[g] as usize).min(5)))
        .collect();
    let power = |i: usize| {
        gens.iter()
            .filter(|&&(g, r)| distance(g, i) <= r)
            .count()
            .min(2) as u8
    };
    for i in at(GOLEM) {
        t[i] = fix(i, 1 + power(i));
    }
    for i in at(SMITHY) {
        t[i] = fix(i, 1 + on(i, GOLEM) + power(i).min(1));
    }
    for i in at(SYNTH) {
        t[i] = fix(i, 1 + on(i, SURGEON) + power(i).min(1));
    }
    for i in at(SURGEON) {
        t[i] = fix(i, copy(&t, i, SYNTH));
    }
    for i in at(ALCHEMY) {
        t[i] = fix(i, 1 + count(b, i, THAUM));
    }
    for i in at(CORRUPT) {
        t[i] = fix(i, 1 + on(i, THAUM) + on(i, ALTAR));
    }
    for i in at(ARMOURY) {
        t[i] = fix(i, 1 + on(i, SMITHY) + on(i, ALCHEMY));
    }
    for i in at(GARRISON) {
        t[i] = if on(i, SYNTH) > 0 {
            kinds[i] = STEEL;
            fix(i, 2 + power(i).min(1))
        } else if on(i, SPYMASTER) > 0 {
            kinds[i] = LEGION;
            fix(i, 2 + on(i, ARMOURY))
        } else {
            fix(i, 1 + on(i, COMMANDER) + on(i, ARMOURY))
        };
    }
    for i in at(COMMANDER) {
        let n = neighbours(i)
            .filter(|&j| matches!(kinds[j], GARRISON | STEEL))
            .count() as u8;
        t[i] = fix(i, n.max(1));
    }

    let mut reach = [false; N];
    reach[ENTRANCE] = true;
    let mut stack = vec![ENTRANCE];
    while let Some(i) = stack.pop() {
        for j in neighbours(i) {
            if !reach[j] && linked(kinds[i], kinds[j]) {
                reach[j] = true;
                stack.push(j);
            }
        }
    }
    Analysis {
        kinds,
        tiers: t,
        reach,
    }
}

/// 从 `from` 走到 `to` 还要补几格通路；走不通返回 25。
pub fn missing_paths(kinds: &Board, from: usize, to: usize) -> u32 {
    const FAR: u32 = 25;
    let mut best = [FAR; N];
    best[from] = 0;
    let mut queue = std::collections::VecDeque::from([(from, 0u32)]);
    while let Some((i, d)) = queue.pop_front() {
        if d > best[i] {
            continue;
        }
        if i == to {
            return d;
        }
        let here = if kinds[i] == EMPTY { PATH } else { kinds[i] };
        for j in neighbours(i) {
            let empty = kinds[j] == EMPTY;
            if !empty && !linked(here, kinds[j]) {
                continue;
            }
            let nd = d + u32::from(empty);
            if nd < best[j] {
                best[j] = nd;
                if empty {
                    queue.push_back((j, nd));
                } else {
                    queue.push_front((j, nd));
                }
            }
        }
    }
    FAR
}
