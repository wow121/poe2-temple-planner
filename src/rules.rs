//! 棋盘规则：谁能连谁、每间房几级、从入口能走到哪。

pub const N: usize = 81;
/// 前厅在棋盘外，挨着底边正中这格，作用等于四向通路。
pub const FOYER_CELL: usize = 76;
/// 阿兹里的殿堂在棋盘外，挨着顶边正中这格。
pub const ATZIRI_CELL: usize = 4;
/// 路线计算里的两个棋盘外节点。
pub const FOYER: usize = 81;
pub const ATZIRI: usize = 82;
pub const MAX_COMPUTED_TIER: u8 = 3;

// 编号和 web/index.html 里 T 的顺序一一对应，改一边必须改另一边。
pub const EMPTY: u8 = 0;
/// 形状不明的通路，按四向算。坍塌的房间变成的通路也用它。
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
// 19 空着，网页那边用来放“女王”这个标签。
pub const BLOCKED: u8 = 20;
/// 护卫间挨密探书房变成的毒蛇亲卫。
pub const LEGION: u8 = 21;
/// 护卫间挨义体研究所变成的钢肤营区。
pub const STEEL: u8 = 22;
/// 杀掉建筑师后能放的奖励房：通货、传承宝石、萃取、传奇、石板、符文。
pub const CURRENCY: u8 = 23;
pub const LINEAGE: u8 = 24;
pub const EXTRACTION: u8 = 25;
pub const UNIQUE: u8 = 26;
pub const TABLET: u8 = 27;
pub const RUNE: u8 = 28;
pub const KINDS: usize = 29;
/// 有形状的通路 = SHAPED + 出口掩码。
const SHAPED: u8 = 32;
pub const NORTH: u8 = 1;
pub const EAST: u8 = 2;
pub const SOUTH: u8 = 4;
pub const WEST: u8 = 8;

pub type Board = [u8; N];

pub const fn path(exits: u8) -> u8 {
    SHAPED + exits
}

pub fn is_path(code: u8) -> bool {
    code == PATH || (SHAPED..SHAPED + 16).contains(&code)
}

/// 通路朝哪几面有出口。
fn exits(code: u8) -> u8 {
    if code >= SHAPED {
        code - SHAPED
    } else {
        15
    }
}

pub fn is_valid(code: u8) -> bool {
    code <= BLOCKED
        || (CURRENCY..=RUNE).contains(&code)
        || (is_path(code) && exits(code).count_ones() >= 2)
}

/// 杀掉建筑师后放的房间，包括谒见厅。
pub fn is_reward(k: u8) -> bool {
    matches!(k, ACCESS | RESTRICTED) || (CURRENCY..=RUNE).contains(&k)
}

/// 能作为手牌打出的卡。
pub fn is_card(code: u8) -> bool {
    (GARRISON..=VAULT).contains(&code) || (code >= SHAPED && is_valid(code))
}

/// 相邻的格子，以及从 `i` 看过去的方向。
pub fn around(i: usize) -> impl Iterator<Item = (usize, u8)> {
    let (r, c) = (i / 9, i % 9);
    [
        (r > 0).then(|| (i - 9, NORTH)),
        (c < 8).then(|| (i + 1, EAST)),
        (r < 8).then(|| (i + 9, SOUTH)),
        (c > 0).then(|| (i - 1, WEST)),
    ]
    .into_iter()
    .flatten()
}

pub fn neighbours(i: usize) -> impl Iterator<Item = usize> {
    around(i).map(|(j, _)| j)
}

fn opposite(dir: u8) -> u8 {
    if dir > 2 {
        dir >> 2
    } else {
        dir << 2
    }
}

/// 两间相邻的房间会不会互相升级或变身，会才有门。
fn interacts(a: u8, b: u8) -> bool {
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

/// `a` 和它 `dir` 方向的邻居 `b` 之间有没有门。传实际种类，通路要带形状。
fn linked(a: u8, b: u8, dir: u8) -> bool {
    if [a, b].iter().any(|&k| k == EMPTY || k == BLOCKED) {
        return false;
    }
    match (is_path(a), is_path(b)) {
        (true, true) => true,
        // 发电机只认正对着它的通路出口，其他房间贴着通路就行。
        (true, false) => b != GENERATOR || exits(a) & dir != 0,
        (false, true) => a != GENERATOR || exits(b) & opposite(dir) != 0,
        (false, false) if a == ARCHITECT || b == ARCHITECT => a != GENERATOR && b != GENERATOR,
        // 奖励房挨着普通房间就通（玩家在游戏里确认过工坊）。两间奖励房之间没有依据，先当不通。
        (false, false) if is_reward(a) || is_reward(b) => {
            is_reward(a) != is_reward(b) && a != GENERATOR && b != GENERATOR
        }
        (false, false) => interacts(a, b),
    }
}

/// 每种房间最多接几间同类的升级来源，再多就没有门，也放不下。
fn caps(k: u8) -> &'static [(u8, u8)] {
    match k {
        GARRISON => &[(COMMANDER, 1), (ARMOURY, 1), (SPYMASTER, 1), (SYNTH, 1)],
        COMMANDER => &[(GARRISON, 3)],
        ARMOURY => &[(SMITHY, 1), (ALCHEMY, 1)],
        SMITHY => &[(GOLEM, 1)],
        GENERATOR => &[(THAUM, 1)],
        SYNTH => &[(SURGEON, 1)],
        CORRUPT => &[(THAUM, 1)],
        ALCHEMY => &[(THAUM, 2)],
        _ => &[],
    }
}

/// 护卫间旁边不能同时有的两种房间。
const GARRISON_EITHER: [(u8, u8); 2] = [(SPYMASTER, COMMANDER), (SYNTH, ARMOURY)];

fn count(b: &Board, i: usize, k: u8) -> u8 {
    neighbours(i).filter(|&j| b[j] == k).count() as u8
}

/// `i` 刚放上的房间有没有超限。旁边原本就超限的不算它的账。
fn conflicts(b: &Board, i: usize) -> bool {
    let card = b[i];
    std::iter::once(i).chain(neighbours(i)).any(|j| {
        let mine = |k: u8| j == i || k == card;
        caps(b[j])
            .iter()
            .any(|&(k, max)| mine(k) && count(b, j, k) > max)
            || (b[j] == GARRISON
                && GARRISON_EITHER.iter().any(|&(x, y)| {
                    (mine(x) || mine(y)) && count(b, j, x) > 0 && count(b, j, y) > 0
                }))
    })
}

/// `kinds` 是 `analyse` 算出的实际种类（护卫间可能已变身）。
pub fn can_place(b: &Board, kinds: &Board, card: u8, i: usize) -> bool {
    if b[i] != EMPTY || (card == ALTAR && b.contains(&ALTAR)) {
        return false;
    }
    let anchored = if is_path(card) {
        // 至少一个出口对着已有通路或前厅；不能从房间接出来。
        (i == FOYER_CELL && exits(card) & SOUTH != 0)
            || around(i).any(|(j, dir)| exits(card) & dir != 0 && is_path(b[j]))
    } else {
        (i == FOYER_CELL && card != GENERATOR)
            || around(i).any(|(j, dir)| {
                kinds[j] != ARCHITECT
                    && !is_reward(kinds[j])
                    && linked(card, kinds[j], dir)
                    && (card != GENERATOR || is_path(b[j]))
            })
    };
    if !anchored {
        return false;
    }
    let mut next = *b;
    next[i] = card;
    !conflicts(&next, i)
}

/// 每格被几个发电机供电：先进正对它的通路，再沿通路传。
fn powered(b: &Board, tiers: &[u8; N]) -> [u8; N] {
    let mut out = [0u8; N];
    for g in (0..N).filter(|&i| b[i] == GENERATOR) {
        let range = (2 + tiers[g]).min(5);
        let mut steps = [0u8; N];
        let mut lit = [false; N];
        let mut queue = std::collections::VecDeque::new();
        for (j, dir) in around(g) {
            if is_path(b[j]) && exits(b[j]) & opposite(dir) != 0 {
                steps[j] = 1;
                queue.push_back(j);
            }
        }
        while let Some(i) = queue.pop_front() {
            if steps[i] >= range {
                continue;
            }
            for j in neighbours(i) {
                if !is_path(b[j]) {
                    lit[j] = true;
                } else if steps[j] == 0 {
                    steps[j] = steps[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        for i in 0..N {
            out[i] += u8::from(lit[i]);
        }
    }
    out
}

pub struct Analysis {
    pub kinds: Board,
    pub tiers: [u8; N],
    pub reach: [bool; N],
    /// 哪几面有门，方向同通路出口；通往前厅和阿兹里的殿堂的也算。
    pub doors: [u8; N],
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
    let supply = powered(b, &t);
    let power = |i: usize| supply[i].min(2);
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

    let open = |i: usize| kinds[i] != EMPTY && kinds[i] != BLOCKED && kinds[i] != GENERATOR;
    let mut doors = [0u8; N];
    for i in 0..N {
        doors[i] = around(i)
            .filter(|&(j, d)| linked(kinds[i], kinds[j], d))
            .fold(0, |m, (_, d)| m | d);
        if open(i) {
            doors[i] |= match i {
                FOYER_CELL => SOUTH,
                ATZIRI_CELL => NORTH,
                _ => 0,
            };
        }
    }
    let mut reach = [false; N];
    let mut stack = vec![];
    if open(FOYER_CELL) {
        reach[FOYER_CELL] = true;
        stack.push(FOYER_CELL);
    }
    while let Some(i) = stack.pop() {
        for (j, dir) in around(i) {
            if !reach[j] && linked(kinds[i], kinds[j], dir) {
                reach[j] = true;
                stack.push(j);
            }
        }
    }
    Analysis {
        kinds,
        tiers: t,
        reach,
        doors,
    }
}

/// 从 `from` 走到 `to` 还要补几格通路；走不通返回 `FAR`。
/// 两端可以是格子，也可以是 `FOYER` 或 `ATZIRI`。
pub fn missing_paths(kinds: &Board, from: usize, to: usize) -> u32 {
    gaps(kinds, from)[to]
}

pub const FAR: u32 = 25;

/// 从 `from` 走到每一格还要补几格通路。
pub fn gaps(kinds: &Board, from: usize) -> [u32; N + 2] {
    let mut best = [FAR; N + 2];
    best[from] = 0;
    let mut queue = std::collections::VecDeque::from([(from, 0u32)]);
    while let Some((i, d)) = queue.pop_front() {
        if d > best[i] {
            continue;
        }
        // 棋盘外的节点和待补的空格都当四向通路。
        let code = |x: usize| {
            if x >= N || kinds[x] == EMPTY {
                PATH
            } else {
                kinds[x]
            }
        };
        let inside = (i < N).then(|| around(i)).into_iter().flatten();
        let outside = match i {
            FOYER_CELL => Some((FOYER, SOUTH)),
            ATZIRI_CELL => Some((ATZIRI, NORTH)),
            FOYER => Some((FOYER_CELL, NORTH)),
            ATZIRI => Some((ATZIRI_CELL, SOUTH)),
            _ => None,
        };
        for (j, dir) in inside.chain(outside) {
            let empty = j < N && kinds[j] == EMPTY;
            // 通路只能接着通路铺。
            if (empty && !is_path(code(i))) || !linked(code(i), code(j), dir) {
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
    best
}
