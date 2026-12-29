//! 摆完之后怎么走：把走得到的房间都清一遍，首领放最后，尽量少走回头路。
use crate::rules::*;
use std::collections::VecDeque;

const NODES: usize = N + 2;

#[derive(Debug, Default)]
pub struct Route {
    /// 逐格走法，从 `FOYER` 开始，相邻两项之间一定有门。
    pub walk: Vec<usize>,
    /// 房间第一次进去的先后。
    pub stops: Vec<usize>,
}

/// 从每一点出发的步数和上一格。
struct Map {
    dist: Vec<[u32; NODES]>,
    prev: Vec<[usize; NODES]>,
}

impl Map {
    fn new(a: &Analysis) -> Self {
        let mut next = vec![vec![]; NODES];
        for (i, links) in next.iter_mut().enumerate().take(N) {
            links.extend(around(i).filter(|x| a.doors[i] & x.1 != 0).map(|x| x.0));
        }
        for (cell, dir, node) in [(FOYER_CELL, SOUTH, FOYER), (ATZIRI_CELL, NORTH, ATZIRI)] {
            if a.doors[cell] & dir != 0 {
                next[cell].push(node);
                next[node].push(cell);
            }
        }
        let mut dist = vec![[u32::MAX; NODES]; NODES];
        let mut prev = vec![[0; NODES]; NODES];
        for from in 0..NODES {
            dist[from][from] = 0;
            let mut queue = VecDeque::from([from]);
            while let Some(i) = queue.pop_front() {
                for &j in &next[i] {
                    if dist[from][j] == u32::MAX {
                        dist[from][j] = dist[from][i] + 1;
                        prev[from][j] = i;
                        queue.push_back(j);
                    }
                }
            }
        }
        Map { dist, prev }
    }

    fn length(&self, order: &[usize], last: &[usize]) -> u32 {
        let mut at = FOYER;
        let mut sum = 0;
        for &x in order.iter().chain(last) {
            sum += self.dist[at][x];
            at = x;
        }
        sum
    }

    /// 先每次去最近的，再反复翻转一段或挪动一间，直到短不下去。
    fn order(&self, mut left: Vec<usize>, last: &[usize]) -> Vec<usize> {
        let mut order = vec![];
        let mut at = FOYER;
        while let Some(n) = (0..left.len()).min_by_key(|&n| self.dist[at][left[n]]) {
            at = left.swap_remove(n);
            order.push(at);
        }
        let mut best = self.length(&order, last);
        loop {
            let before = best;
            for i in 0..order.len() {
                for j in 0..order.len() {
                    let mut flipped = order.clone();
                    if i < j {
                        flipped[i..=j].reverse();
                    }
                    let mut moved = order.clone();
                    let x = moved.remove(i);
                    moved.insert(j, x);
                    for o in [flipped, moved] {
                        let l = self.length(&o, last);
                        if l < best {
                            best = l;
                            order = o;
                        }
                    }
                }
            }
            if best == before {
                return order;
            }
        }
    }
}

pub fn route(b: &Board, floor: &Board) -> Route {
    let a = analyse(b, floor);
    let map = Map::new(&a);
    let reached = |k: u8| (0..N).find(|&i| a.reach[i] && a.kinds[i] == k);
    let rooms: Vec<usize> = (0..N)
        .filter(|&i| a.reach[i] && !is_path(a.kinds[i]) && a.kinds[i] != ARCHITECT)
        .collect();
    let mut bosses: Vec<usize> = reached(ARCHITECT).into_iter().collect();
    // 没进过谒见厅，女王的门打不开。
    if reached(ACCESS).is_some() && map.dist[FOYER][ATZIRI] != u32::MAX {
        bosses.push(ATZIRI);
    }
    let mut swapped = bosses.clone();
    swapped.reverse();
    let order = [bosses, swapped]
        .into_iter()
        .map(|last| {
            let mut o = map.order(rooms.clone(), &last);
            o.extend(last);
            o
        })
        .min_by_key(|o| map.length(o, &[]))
        .unwrap_or_default();

    let mut out = Route::default();
    if order.is_empty() {
        return out;
    }
    out.walk.push(FOYER);
    let mut at = FOYER;
    for &goal in &order {
        // 路过时已经清掉了。
        if out.stops.contains(&goal) {
            continue;
        }
        let mut leg = vec![];
        let mut i = goal;
        while i != at {
            leg.push(i);
            i = map.prev[at][i];
        }
        for &i in leg.iter().rev() {
            out.walk.push(i);
            if order.contains(&i) && !out.stops.contains(&i) {
                out.stops.push(i);
            }
        }
        at = goal;
    }
    out
}
