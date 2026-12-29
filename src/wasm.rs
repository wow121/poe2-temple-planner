//! 给网页用的接口：输入输出都走一块固定的字节缓冲区。
//!
//! 输入：棋盘 81 + 最低等级 81 + 目标 + 升级纹章数 + 手牌数 + 手牌 + 指定房间纹章数 + 房间。
//! `analyse` 输出：种类 81 + 等级 81 + 可达 81 + 哪几面有门 81。
//! `route` 输出：步数（两字节，低位在前）和逐格走法，停留数和停留的格。
//! `spots` 输入的第一张手牌是要放的奖励房，输出每格还要铺几张通路，0 是别放。
//! 81 是前厅，82 是阿兹里的殿堂。
//! `solve` 输出：方案数；每套方案依次是棋盘 81、最低等级 81、
//! 剩余手牌数和手牌、步数和 (卡, 格)、该锁的格数和格、想要的卡数和 (卡, 格)。
//! 卡为 255 表示升级纹章。
use crate::route::route;
use crate::rules::*;
use crate::solver::{self, Goal, Step};
use crate::spots::spots;
use std::cell::RefCell;

const SIZE: usize = 2048;
const MAX_HAND: usize = 9;
const MAX_STORED: usize = 6;
const NONE: u8 = 255;

/// 分组数随牌数翻倍，牌多时每组少留一些，免得算太久。
fn beam(cards: usize) -> usize {
    match cards {
        0..=6 => 40,
        7 => 24,
        8 => 14,
        9 => 9,
        10 => 6,
        _ => 3,
    }
}

thread_local! {
    static BUF: RefCell<[u8; SIZE]> = const { RefCell::new([0; SIZE]) };
}

struct Input {
    board: Board,
    floor: Board,
    goal: Goal,
    upgrades: u8,
    hand: Vec<u8>,
    stored: Vec<u8>,
}

fn read() -> Input {
    BUF.with_borrow(|b| {
        let mut board = [EMPTY; N];
        let mut floor = [0; N];
        for i in 0..N {
            board[i] = if is_valid(b[i]) { b[i] } else { EMPTY };
            floor[i] = b[N + i].min(4);
        }
        let n = usize::from(b[2 * N + 2]).min(MAX_HAND);
        let at = 2 * N + 3 + n;
        let m = usize::from(b[at]).min(MAX_STORED);
        Input {
            board,
            floor,
            goal: Goal::ALL[usize::from(b[2 * N]).min(3)],
            upgrades: b[2 * N + 1].min(6),
            hand: b[2 * N + 3..at].to_vec(),
            stored: b[at + 1..at + 1 + m].to_vec(),
        }
    })
}

fn write(out: &[u8]) {
    BUF.with_borrow_mut(|b| b[..out.len()].copy_from_slice(out));
}

#[no_mangle]
pub extern "C" fn buffer() -> *mut u8 {
    BUF.with(|b| b.as_ptr().cast())
}

#[no_mangle]
pub extern "C" fn analyse_board() {
    let i = read();
    let a = analyse(&i.board, &i.floor);
    let mut out = a.kinds.to_vec();
    out.extend(a.tiers);
    out.extend(a.reach.map(u8::from));
    out.extend(a.doors);
    write(&out);
}

#[no_mangle]
pub extern "C" fn route_board() {
    let i = read();
    let r = route(&i.board, &i.floor);
    let mut out = (r.walk.len() as u16).to_le_bytes().to_vec();
    out.extend(r.walk.iter().map(|&c| c as u8));
    out.push(r.stops.len() as u8);
    out.extend(r.stops.iter().map(|&c| c as u8));
    write(&out);
}

#[no_mangle]
pub extern "C" fn spots_board() {
    let i = read();
    let room = i.hand.first().copied().unwrap_or(RESTRICTED);
    write(&spots(&i.board, &i.floor, room));
}

#[no_mangle]
pub extern "C" fn solve_board() {
    let i = read();
    let plans = solver::solve(
        &i.board,
        &i.floor,
        &i.hand,
        &i.stored,
        i.goal,
        i.upgrades,
        beam(i.hand.len() + i.stored.len()),
    );
    let mut out = vec![plans.len() as u8];
    for p in &plans {
        out.extend(p.board);
        out.extend(p.floor);
        out.push(p.left.len() as u8);
        out.extend(&p.left);
        out.push(p.steps.len() as u8);
        for s in &p.steps {
            out.extend(match *s {
                Step::Place { card, cell } => [card, cell as u8],
                Step::Upgrade { cell } => [NONE, cell as u8],
            });
        }
        let locks = solver::worth_locking(&p.board, &p.floor, i.goal);
        out.push(locks.len() as u8);
        out.extend(locks.iter().map(|&c| c as u8));
        let w = solver::wishes(&p.board, &p.floor, i.goal);
        out.push(w.len() as u8);
        out.extend(w.iter().flat_map(|&(k, c)| [k, c as u8]));
    }
    write(&out);
}
