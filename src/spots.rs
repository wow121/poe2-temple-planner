//! 杀掉建筑师后，奖励房放哪格最省路。
use crate::rules::*;

/// 每个空格放下 `room` 后还要铺几张通路；0 表示不该放。
///
/// 普通奖励房：接上它要几张，加上挡住女王的路害得多绕几张。
/// 谒见厅：同一趟既进得去它、又走得到女王，总共要几张。
/// 现在就连着入口的格子不算：离开神庙它就塌了，白放。
pub fn spots(b: &Board, floor: &Board, room: u8) -> [u8; N] {
    let kinds = analyse(b, floor).kinds;
    let direct = gaps(&kinds, FOYER)[ATZIRI];
    if room == ACCESS {
        return access(b, &kinds);
    }
    let mut out = [0; N];
    for i in (0..N).filter(|&i| b[i] == EMPTY) {
        let mut next = kinds;
        next[i] = room;
        let near = gaps(&next, FOYER);
        let (here, queen) = (near[i], near[ATZIRI]);
        if here == 0 || here == FAR || (queen == FAR && direct != FAR) {
            continue;
        }
        out[i] = (here + queen.saturating_sub(direct)).min(99) as u8;
    }
    out
}

fn access(b: &Board, kinds: &Board) -> [u8; N] {
    let mut out = [0; N];
    for i in (0..N).filter(|&i| b[i] == EMPTY) {
        let mut next = *kinds;
        next[i] = ACCESS;
        let near = gaps(&next, FOYER);
        if near[i] == 0 {
            continue;
        }
        // 两条路在某格分岔，分岔前的只铺一次。
        let total = (0..N)
            .filter(|&v| near[v] < FAR)
            .map(|v| {
                let on = gaps(&next, v);
                near[v] + on[i] + on[ATZIRI]
            })
            .min()
            .unwrap_or(FAR);
        if total < FAR {
            out[i] = total as u8;
        }
    }
    out
}
