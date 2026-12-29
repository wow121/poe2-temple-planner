use temple_solver::rules::*;
use temple_solver::solver::*;

/// 从上到下 9 行，字母同网页的存档码；入口和阿兹里自动补上。
fn board(rows: [&str; 9]) -> Board {
    let mut b = [EMPTY; N];
    for (i, ch) in rows.concat().chars().enumerate() {
        b[i] = match ch {
            '.' => EMPTY,
            'p' => PATH,
            'g' => GARRISON,
            'c' => COMMANDER,
            'a' => ARMOURY,
            'y' => SPYMASTER,
            's' => SMITHY,
            'w' => GOLEM,
            'e' => GENERATOR,
            'f' => SYNTH,
            'u' => SURGEON,
            't' => THAUM,
            'b' => ALTAR,
            'r' => CORRUPT,
            'l' => ALCHEMY,
            'A' => ARCHITECT,
            '#' => BLOCKED,
            _ => panic!("未知字母 {ch}"),
        };
    }
    b[ENTRANCE] = PATH;
    b[ATZIRI_CELL] = ATZIRI;
    b
}
const E: &str = ".........";
const AUTO: Board = [0; N];

fn sample() -> Board {
    board([
        E,
        E,
        "....A....",
        E,
        E,
        "....pt...",
        "..gcpb...",
        "...gps...",
        E,
    ])
}

#[test]
fn neighbours_raise_tiers() {
    let a = analyse(
        &board([E, E, E, E, E, E, "...tltrb.", "....p....", E]),
        &AUTO,
    );
    assert_eq!(a.tiers[58], 3, "炼金夹在两个奇术中间");
    assert_eq!(a.tiers[60], 3, "腐化挨奇术和祭坛");
    let a = analyse(
        &board([E, E, E, E, E, E, "...gcg...", "....p....", E]),
        &AUTO,
    );
    assert_eq!(a.tiers[58], 2, "两个护卫间");
    assert_eq!(a.tiers[57], 2);
}

#[test]
fn generator_powers_smithy_and_golem() {
    let a = analyse(
        &board([E, E, E, E, E, "....e....", "....p....", "....psw..", E]),
        &AUTO,
    );
    assert_eq!(a.tiers[68], 3);
    assert_eq!(a.tiers[69], 1, "工坊在 4 格外，1 级发电机够不着");
}

#[test]
fn garrison_transforms() {
    let a = analyse(&board([E, E, E, E, E, E, E, "...ygp...", E]), &AUTO);
    assert_eq!((a.kinds[67], a.tiers[67]), (LEGION, 2));
    let a = analyse(&board([E, E, E, E, E, E, E, "...fgp...", E]), &AUTO);
    assert_eq!((a.kinds[67], a.tiers[67]), (STEEL, 2));
}

#[test]
fn thaumaturge_copies_altar_and_manual_tier_wins() {
    let b = board([E, E, E, E, E, E, "....ptb..", "....p....", E]);
    let mut f = AUTO;
    f[60] = 3;
    assert_eq!(analyse(&b, &f).tiers[59], 3);
}

#[test]
fn unlinked_rooms_are_unreachable_and_altar_is_unique() {
    let b = board([E, E, E, E, E, E, "....pbs..", "....p....", E]);
    let a = analyse(&b, &AUTO);
    assert!(a.reach[59] && !a.reach[60], "祭坛和铁匠之间没有门");
    assert!((0..N).all(|i| !can_place(&b, &a.kinds, ALTAR, i)));
}

#[test]
fn route_goal_closes_the_gap_to_the_architect() {
    let b = sample();
    let p = &solve(&b, &AUTO, &[PATH, PATH, PATH], Goal::Atziri, 0, 20)[0];
    let k = analyse(&p.board, &p.floor).kinds;
    assert_eq!(missing_paths(&k, ENTRANCE, 22), 0);
}

#[test]
fn blocked_cells_are_never_used() {
    let mut b = sample();
    let first = solve(&b, &AUTO, &[CORRUPT], Goal::Money, 0, 20);
    let Step::Place { cell, .. } = first[0].steps[0] else {
        panic!()
    };
    b[cell] = BLOCKED;
    for p in solve(&b, &AUTO, &[CORRUPT], Goal::Money, 0, 20) {
        assert_eq!(p.board[cell], BLOCKED);
    }
}

#[test]
fn every_step_is_legal_in_order() {
    let hand = [CORRUPT, THAUM, ALCHEMY, GOLEM, GENERATOR, PATH];
    for goal in Goal::ALL {
        for p in solve(&sample(), &AUTO, &hand, goal, 1, 20) {
            let mut b = sample();
            for s in &p.steps {
                if let Step::Place { card, cell } = *s {
                    assert!(can_place(&b, &analyse(&b, &AUTO).kinds, card, cell));
                    b[cell] = card;
                }
            }
            assert_eq!(b, p.board);
        }
    }
}

fn brute(b: &mut Board, left: &[u8], placed: usize, goal: Goal, best: &mut f64) {
    *best = best.max(score(b, &AUTO, goal) + 0.3 * placed as f64);
    let kinds = analyse(b, &AUTO).kinds;
    for n in 0..left.len() {
        let mut rest = left.to_vec();
        let card = rest.remove(n);
        for i in 0..N {
            if can_place(b, &kinds, card, i) {
                b[i] = card;
                brute(b, &rest, placed + 1, goal, best);
                b[i] = EMPTY;
            }
        }
    }
}

/// 三张牌时可以穷举，束搜索必须找到同样好的摆法。
#[test]
fn matches_brute_force_on_small_hands() {
    let mut seed = 7u64;
    let mut roll = |m: u64| {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        (seed >> 8) % m
    };
    for _ in 0..60 {
        let hand: Vec<u8> = (0..3).map(|_| 1 + roll(15) as u8).collect();
        let goal = Goal::ALL[roll(4) as usize];
        let mut best = f64::MIN;
        brute(&mut sample(), &hand, 0, goal, &mut best);
        let got = solve(&sample(), &AUTO, &hand, goal, 0, 40)[0].score;
        assert!(
            (best - got).abs() < 1e-6,
            "{goal:?} {hand:?}: 最优 {best}，搜到 {got}"
        );
    }
}
