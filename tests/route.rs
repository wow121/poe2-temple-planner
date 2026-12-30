use temple_solver::route::route;
use temple_solver::rules::*;

const AUTO: Board = [0; N];

/// 只列出有东西的格子。
fn board(cells: &[(usize, u8)]) -> Board {
    let mut b = [EMPTY; N];
    for &(i, k) in cells {
        b[i] = k;
    }
    b
}

/// 正中一条从入口往上的路，到第 `top` 行为止。
fn trunk(top: usize) -> Vec<(usize, u8)> {
    (top..9).map(|r| (r * 9 + 4, path(NORTH | SOUTH))).collect()
}

fn check_walk(b: &Board) -> Vec<usize> {
    let r = route(b, &AUTO);
    let doors = analyse(b, &AUTO).doors;
    assert_eq!(r.walk[0], FOYER);
    for w in r.walk.windows(2) {
        let door = match (w[0], w[1]) {
            (FOYER, FOYER_CELL) | (FOYER_CELL, FOYER) => SOUTH,
            (ATZIRI_CELL, ATZIRI) | (ATZIRI, ATZIRI_CELL) => NORTH,
            (a, b) => around(a).find(|x| x.0 == b).expect("必须相邻").1,
        };
        let from = if w[0] < N { w[0] } else { w[1] };
        assert!(doors[from] & door != 0, "{w:?} 之间没有门");
    }
    r.stops
}

#[test]
fn doors_match_on_both_sides() {
    let mut c = trunk(5);
    c.extend([(57, COMMANDER), (56, GARRISON), (66, VAULT), (65, VAULT)]);
    let a = analyse(&board(&c), &AUTO);
    assert_eq!(a.doors[56], EAST, "护卫间只通指挥官");
    assert_eq!(a.doors[57], EAST | WEST);
    assert_eq!(a.doors[66], EAST, "两间宝库挨着也不通");
    assert_eq!(a.doors[65], 0);
}

#[test]
fn visits_every_reachable_room_and_leaves_the_architect_for_last() {
    let mut c = trunk(3);
    c.extend([(66, GARRISON), (65, COMMANDER), (50, VAULT), (39, VAULT)]);
    c.extend([(22, ARCHITECT), (0, VAULT)]);
    let stops = check_walk(&board(&c));
    assert_eq!(stops.len(), 5, "角落那间走不到");
    assert_eq!(stops[4], 22);
    assert_eq!(stops[..2], [66, 65]);
}

#[test]
fn queen_needs_the_access_chamber() {
    let mut c = trunk(0);
    c.push((66, VAULT));
    assert_eq!(check_walk(&board(&c)), [66]);
    c.push((39, ACCESS));
    assert_eq!(check_walk(&board(&c)), [66, 39, ATZIRI]);
}

/// 玩家报告：女王门口是发电机，照样打得了女王。
#[test]
fn queen_is_reachable_through_a_generator() {
    let mut c = trunk(1);
    c.extend([(ATZIRI_CELL, GENERATOR), (14, ACCESS)]);
    let b = board(&c);
    assert_eq!(analyse(&b, &AUTO).doors[ATZIRI_CELL], NORTH | SOUTH);
    assert_eq!(check_walk(&b), [14, ATZIRI_CELL, ATZIRI]);
}

#[test]
fn nothing_to_visit_means_no_route() {
    assert!(route(&board(&trunk(5)), &AUTO).walk.is_empty());
    assert!(route(&[EMPTY; N], &AUTO).walk.is_empty());
}

/// 试遍所有先后，走法不该比最短的长。
#[test]
fn as_short_as_trying_every_order() {
    // 横着两条岔路，房间分散在两头和半路上。
    let mut c = trunk(2);
    for i in [55, 56, 57, 59, 60, 61, 29, 30, 32, 33] {
        c.push((i, path(EAST | WEST)));
    }
    let rooms = [46, 65, 52, 70, 38, 42, 13];
    c.extend(rooms.map(|i| (i, VAULT)));
    let b = board(&c);
    assert_eq!(check_walk(&b).len(), rooms.len());

    let doors = analyse(&b, &AUTO).doors;
    let steps = |from: usize| {
        let mut d = [99usize; N];
        d[from] = 0;
        for _ in 0..N {
            for i in 0..N {
                for (j, dir) in around(i) {
                    if doors[i] & dir != 0 {
                        d[j] = d[j].min(d[i] + 1);
                    }
                }
            }
        }
        d
    };
    let from: Vec<_> = (0..N).map(steps).collect();
    fn shortest(at: usize, left: &[usize], from: &[[usize; N]]) -> usize {
        (0..left.len())
            .map(|n| {
                let mut rest = left.to_vec();
                let x = rest.remove(n);
                from[at][x] + shortest(x, &rest, from)
            })
            .min()
            .unwrap_or(0)
    }
    let best = 1 + shortest(FOYER_CELL, &rooms, &from);
    assert_eq!(route(&b, &AUTO).walk.len() - 1, best);
}

/// 玩家报告：奖励房挨着工坊是连通的，两间奖励房挨着也连通。
#[test]
fn reward_rooms_open_from_the_room_beside_them() {
    let mut c = trunk(5);
    c.extend([(66, SMITHY), (65, GOLEM), (56, RUNE), (55, TABLET)]);
    let b = board(&c);
    let a = analyse(&b, &AUTO);
    assert_eq!(a.doors[56], SOUTH | WEST);
    assert_eq!(a.doors[55], EAST);
    assert_eq!(check_walk(&b), [66, 65, 56, 55]);
    // 不能从奖励房往外接房间。
    assert!(!can_place(&b, &a.kinds, VAULT, 46));
}
