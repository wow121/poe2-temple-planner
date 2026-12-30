use temple_solver::rules::*;
use temple_solver::solver::*;

/// 从上到下 9 行，字母同网页的存档码。
fn board(rows: [&str; 9]) -> Board {
    let mut b = [EMPTY; N];
    for (i, ch) in rows.concat().chars().enumerate() {
        b[i] = match ch {
            '.' => EMPTY,
            'p' => PATH,
            '│' => path(NORTH | SOUTH),
            '─' => path(EAST | WEST),
            '└' => path(NORTH | EAST),
            '┌' => path(EAST | SOUTH),
            '┼' => path(NORTH | EAST | SOUTH | WEST),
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
            'K' => ACCESS,
            '1' => CURRENCY,
            '2' => LINEAGE,
            '4' => UNIQUE,
            '6' => RUNE,
            '5' => TABLET,
            '#' => BLOCKED,
            _ => panic!("未知字母 {ch}"),
        };
    }
    b
}
const E: &str = ".........";
const P: &str = "....p....";
const AUTO: Board = [0; N];
const STRAIGHT: u8 = path(NORTH | SOUTH);
const FLAT: u8 = path(EAST | WEST);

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
        P,
    ])
}

fn legal(b: &Board, card: u8) -> Vec<usize> {
    let kinds = analyse(b, &AUTO).kinds;
    (0..N).filter(|&i| can_place(b, &kinds, card, i)).collect()
}

#[test]
fn neighbours_raise_tiers() {
    let a = analyse(&board([E, E, E, E, E, E, "...tltrb.", P, P]), &AUTO);
    assert_eq!(a.tiers[58], 3, "炼金夹在两个奇术中间");
    assert_eq!(a.tiers[60], 3, "腐化挨奇术和祭坛");
    let a = analyse(&board([E, E, E, E, E, E, "...gcg...", P, P]), &AUTO);
    assert_eq!(a.tiers[58], 2, "两个护卫间");
    assert_eq!(a.tiers[57], 2);
}

#[test]
fn paths_grow_only_from_paths_their_exits_face() {
    let b = board([E, E, E, E, E, E, "....g....", P, P]);
    assert_eq!(legal(&b, STRAIGHT), Vec::<usize>::new(), "上面被房间挡住");
    assert_eq!(legal(&b, FLAT), [66, 68, 75, 77], "横路只能接在左右");
    assert!(!legal(&b, path(15)).contains(&49), "不能从房间接出通路");
    let empty = [EMPTY; N];
    assert_eq!(legal(&empty, STRAIGHT), [FOYER_CELL], "第一格从前厅接");
    assert!(legal(&empty, FLAT).is_empty(), "横路没有朝前厅的出口");
}

#[test]
fn neighbouring_path_shape_does_not_matter_for_placing() {
    // 已有的竖路没有朝右的出口，新的横路照样能接，房间也能贴。
    let b = board([E, E, E, E, E, E, E, E, "....│...."]);
    assert!(legal(&b, FLAT).contains(&77));
    assert!(legal(&b, GARRISON).contains(&77));
}

#[test]
fn generator_needs_a_path_exit_facing_it() {
    let b = board([E, E, E, E, E, E, E, E, "....│...."]);
    assert_eq!(legal(&b, GENERATOR), [67], "竖路只有上面那格能接发电机");
}

#[test]
fn power_travels_along_paths() {
    let a = analyse(&board([E, E, E, E, E, E, E, "...epps..", P]), &AUTO);
    assert_eq!(a.tiers[69], 2, "隔两格通路，1 级发电机够得着");
    let a = analyse(&board([E, E, E, E, E, E, E, "..epppps.", P]), &AUTO);
    assert_eq!(a.tiers[70], 1, "隔四格就够不着");
    let a = analyse(
        &board([E, E, E, E, E, E, "...es....", "....p....", P]),
        &AUTO,
    );
    assert_eq!(a.tiers[58], 1, "贴着发电机但没有通路传电");
}

#[test]
fn garrison_transforms() {
    let a = analyse(&board([E, E, E, E, E, E, E, "...ygp...", P]), &AUTO);
    assert_eq!((a.kinds[67], a.tiers[67]), (LEGION, 2));
    let a = analyse(&board([E, E, E, E, E, E, E, "...fgp...", P]), &AUTO);
    assert_eq!((a.kinds[67], a.tiers[67]), (STEEL, 2));
}

#[test]
fn thaumaturge_copies_altar_and_manual_tier_wins() {
    let b = board([E, E, E, E, E, E, "....ptb..", P, P]);
    let mut f = AUTO;
    f[60] = 3;
    assert_eq!(analyse(&b, &f).tiers[59], 3);
}

#[test]
fn unlinked_rooms_are_unreachable_and_altar_is_unique() {
    let b = board([E, E, E, E, E, E, "....pbs..", P, P]);
    let a = analyse(&b, &AUTO);
    assert!(a.reach[59] && !a.reach[60], "祭坛和铁匠之间没有门");
    assert_eq!([59, 58, 76].map(|i| a.doors[i].count_ones()), [1, 2, 2]);
    assert!(legal(&b, ALTAR).is_empty());
}

#[test]
fn architect_links_to_any_touching_room() {
    let b = board([E, E, E, E, E, E, "....A....", "....s....", P]);
    assert!(analyse(&b, &AUTO).reach[58]);
}

#[test]
fn route_goal_closes_the_gap_to_the_architect() {
    // 路在第 6 行，建筑师在第 3 行：两格竖路正好接上。
    let p = &solve(&sample(), &AUTO, &[STRAIGHT; 3], Goal::Atziri, 0, 1000)[0];
    let k = analyse(&p.board, &p.floor).kinds;
    assert_eq!(missing_paths(&k, FOYER, 22), 0);
}

/// 玩家实报：旧版把通路接在了护卫间后面，游戏里放不下。
#[test]
fn paths_are_never_attached_to_a_garrison() {
    let b = board([E, E, E, E, E, "...ppg...", "....ppg..", "...gp....", P]);
    let hand = [STRAIGHT, FLAT, THAUM, SMITHY, ALCHEMY, GOLEM];
    for goal in Goal::ALL {
        for p in solve(&b, &AUTO, &hand, goal, 0, 1000) {
            let mut now = b;
            for s in &p.steps {
                let Step::Place { card, cell } = *s else {
                    continue;
                };
                if is_path(card) {
                    let step = if card == FLAT { 1 } else { 9 };
                    let touches = |j: Option<usize>| j.is_some_and(|j| j < N && is_path(now[j]));
                    assert!(touches(cell.checked_sub(step)) || touches(Some(cell + step)));
                }
                now[cell] = card;
            }
        }
    }
}

#[test]
fn builds_towards_reward_rooms_and_prefers_the_better_one() {
    // 左右各差一格横路，只有一张，应该接通货那边。
    let b = board([E, E, E, E, E, E, "..5.p.1..", P, P]);
    let p = &solve(&b, &AUTO, &[FLAT], Goal::Money, 0, 1000)[0];
    let reach = analyse(&p.board, &p.floor).reach;
    assert!(reach[60] && !reach[56]);
}

#[test]
fn royal_access_is_not_burned_before_the_queen_is_reachable() {
    // 谒见厅只差一格，女王还差两格：先往女王那边修。
    let b = board([E, E, "....p.K..", P, P, P, P, P, P]);
    let p = &solve(&b, &AUTO, &[FLAT, STRAIGHT], Goal::Atziri, 0, 1000)[0];
    assert!(!analyse(&p.board, &p.floor).reach[24]);
    assert_eq!(p.board[13], STRAIGHT);
    // 三张都有时一次接通两边。
    let hand = [FLAT, STRAIGHT, STRAIGHT];
    let p = &solve(&b, &AUTO, &hand, Goal::Atziri, 0, 1000)[0];
    let kinds = analyse(&p.board, &p.floor).kinds;
    let near = gaps(&kinds, FOYER);
    assert_eq!((near[24], near[ATZIRI]), (0, 0));
}

#[test]
fn blocked_cells_are_never_used() {
    let mut b = sample();
    let first = solve(&b, &AUTO, &[CORRUPT], Goal::Money, 0, 1000);
    let Step::Place { cell, .. } = first[0].steps[0] else {
        panic!()
    };
    b[cell] = BLOCKED;
    for p in solve(&b, &AUTO, &[CORRUPT], Goal::Money, 0, 1000) {
        assert_eq!(p.board[cell], BLOCKED);
    }
}

#[test]
fn every_step_is_legal_in_order() {
    let hand = [CORRUPT, THAUM, ALCHEMY, GOLEM, GENERATOR, FLAT];
    for goal in Goal::ALL {
        for p in solve(&sample(), &AUTO, &hand, goal, 1, 1000) {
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
    let mut cards: Vec<u8> = (GARRISON..=VAULT).collect();
    cards.extend([3u8, 5, 6, 9, 10, 12, 15].map(path));
    for _ in 0..80 {
        let hand: Vec<u8> = (0..3)
            .map(|_| cards[roll(cards.len() as u64) as usize])
            .collect();
        let goal = Goal::ALL[roll(4) as usize];
        let mut best = f64::MIN;
        brute(&mut sample(), &hand, 0, goal, &mut best);
        let got = solve(&sample(), &AUTO, &hand, goal, 0, 1000)[0].score;
        assert!(
            (best - got).abs() < 1e-6,
            "{goal:?} {hand:?}: 最优 {best}，搜到 {got}"
        );
    }
}

#[test]
fn upgrade_medallions_are_spent_but_never_stacked() {
    let ups = |b: &Board, floor: &Board, n: u8| {
        let p = solve(b, floor, &[], Goal::Money, n, 1000).remove(0);
        p.steps.len()
    };
    let one = board([E, E, E, E, E, E, "....pr...", P, P]);
    assert_eq!(ups(&one, &AUTO, 1), 1, "1 级也用掉");
    assert_eq!(ups(&one, &AUTO, 2), 1, "同一间不叠加");
    let mut floor = AUTO;
    floor[59] = 2;
    assert_eq!(ups(&one, &floor, 1), 0, "以前升过的不再推荐");
    let two = board([E, E, E, E, E, E, "...gpr...", P, P]);
    assert_eq!(ups(&two, &AUTO, 2), 2, "两间各用一个");
}

/// 玩家报告：右下的铁匠都已经接着一间工坊，游戏里再放工坊放不下。
#[test]
fn a_smithy_takes_only_one_golem_works() {
    let b = board([
        ".4....K.5",
        ".......2.",
        "..r......",
        "5.tl┌.A.1",
        "2...│....",
        "....┼....",
        "..6.┼.s..",
        "....┼sws.",
        ".6..┼..a.",
    ]);
    let golem = legal(&b, GOLEM);
    assert!(!golem.contains(&61) && !golem.contains(&71), "{golem:?}");
    let mut hand = vec![GOLEM, SMITHY, GARRISON, path(15), VAULT, ARMOURY];
    hand.extend([ALCHEMY, VAULT, SPYMASTER, ARMOURY, SYNTH]);
    for goal in Goal::ALL {
        for p in solve(&b, &AUTO, &hand, goal, 0, 300) {
            for i in (0..N).filter(|&i| p.board[i] == SMITHY) {
                let n = neighbours(i).filter(|&j| p.board[j] == GOLEM).count();
                assert!(n <= 1);
            }
        }
    }
}

#[test]
fn rooms_already_over_the_limit_do_not_block_others() {
    // 铁匠已经夹在两间工坊中间，旁边照样能放仓库。
    let b = board([E, E, E, E, E, E, "...wsw...", P, P]);
    assert!(legal(&b, ARMOURY).contains(&49));
}

/// 玩家报告：同样的棋盘和手牌，每次算出来都不一样。
#[test]
fn same_input_gives_the_same_plans() {
    let mut b = [EMPTY; N];
    for i in [40, 49, 58, 67, 76] {
        b[i] = path(15);
    }
    let hand = [GARRISON, path(5), SMITHY, CORRUPT, ALCHEMY];
    for goal in Goal::ALL {
        let run = || {
            solve(&b, &[0; N], &hand, goal, 1, 100)
                .into_iter()
                .map(|p| (p.board, p.floor, p.steps))
                .collect::<Vec<_>>()
        };
        let first = run();
        for _ in 0..5 {
            assert!(run() == first);
        }
    }
}
