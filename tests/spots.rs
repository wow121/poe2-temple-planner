use temple_solver::rules::*;
use temple_solver::spots::spots;

const AUTO: Board = [0; N];

/// 正中一条路，从入口铺到第 4 行，离女王还差三格。
fn trunk() -> Board {
    let mut b = [EMPTY; N];
    for r in 3..9 {
        b[r * 9 + 4] = path(NORTH | SOUTH);
    }
    b
}

#[test]
fn counts_the_paths_still_needed() {
    let s = spots(&trunk(), &AUTO, CURRENCY);
    assert_eq!(s[68], 0, "贴着路，离开就塌");
    assert_eq!(s[67], 0, "已经有东西");
    assert_eq!((s[69], s[70], s[71]), (1, 2, 3));
}

#[test]
fn blocking_the_way_to_the_queen_costs_extra() {
    let s = spots(&trunk(), &AUTO, CURRENCY);
    assert_eq!(s[13], 3, "接它一张，女王的路多绕两张");
    assert_eq!(s[12], 2, "放旁边就不挡");
}

#[test]
fn access_chamber_belongs_beside_the_way_to_the_queen() {
    let s = spots(&trunk(), &AUTO, ACCESS);
    // 贴着还没铺的那三格，顺路就能进。
    assert_eq!((s[12], s[14]), (3, 3));
    assert_eq!(s.iter().filter(|&&x| x > 0).min(), Some(&3));
    assert_eq!(s[71], 3 + 3, "离得远要另修一条");
}
