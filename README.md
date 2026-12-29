# 神庙摆卡助手

流放之路2 瓦尔神庙的摆卡求解器。画出现有房间，选手上的房间卡和目标，它算出每张卡放哪一格、按什么顺序放。

打开就能用：https://wow121.github.io/poe2-temple-planner/

## 结构

| 位置 | 内容 |
|---|---|
| `src/rules.rs` | 棋盘规则：哪些房间相连、怎么升级、从入口能走到哪 |
| `src/solver.rs` | 按目标打分，用束搜索找摆法 |
| `src/spots.rs` | 建筑师的奖励房放哪格最省路 |
| `src/route.rs` | 摆完后的刷图路线：清完走得到的房间，首领放最后，少走回头路 |
| `src/wasm.rs` | 给网页用的 WebAssembly 接口 |
| `web/index.html` | 界面，计算全部在浏览器里完成 |
| `tests/solver.rs` | 规则测试；三张手牌时和穷举结果对照 |
| `tests/smoke.mjs` | 真浏览器走一遍主流程 |

## 本地运行

```sh
rustup target add wasm32-unknown-unknown
cargo test --release
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/temple_solver.wasm web/temple.wasm
python3 -m http.server 8000 -d web
```

推送到 `main` 后，GitHub Actions 会测试、编译并部署到 GitHub Pages。

## 规则来源和不确定的地方

- 纹章效果和译名来自 poe2db；最多带 6 个，满了捡不起新掉的，所以能用就用。
- 摆放规则参考 PoE2 Wiki 和 [Atziri Temple Assistant](https://github.com/ex3ma1/atziri-temple-assistant) 整理的资料：通路卡不能旋转，至少一个出口对着已有通路，不能从房间往外接；发电机要正对通路出口。
- 还不确定：指挥官要几个护卫间、发电范围怎么数、同一房间旁能接几个同类房间。
- 不预测坍塌。推荐按打分得出，权重在 `src/solver.rs` 里，可以自己改。

玩家自制，与 Grinding Gear Games 无关。`web/icons/` 里的图标是游戏素材，版权归 Grinding Gear Games。
