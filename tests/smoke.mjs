// 用真浏览器打开构建好的网页走一遍主流程，并留截图。
import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {mkdirSync} from 'node:fs';
const url = process.argv[2] ?? 'http://localhost:8000/';
mkdirSync('shots', {recursive: true});
const browser = await chromium.launch();
const page = await browser.newPage({viewport: {width: 1360, height: 1000}});
page.setDefaultTimeout(8000);
const errors = [];
page.on('pageerror', e => errors.push(e.message));
page.on('console', m => m.type() === 'error' && errors.push(m.text()));
const at = i => `#board [data-i="${i}"]`;
const cell = i => page.locator(at(i));
// 格子里现在是图标，读它的说明文字，例如“牺牲祭坛 3 级”
const text = async i => (await cell(i).getAttribute('aria-label')).split('：')[1];
const main = page.locator('#main');
const shot = name => page.screenshot({path: `shots/${name}.png`, fullPage: true});
const center = async t => { const b = await page.locator(t).boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
const drag = async (from, to) => {
  await page.locator(from).scrollIntoViewIfNeeded();
  await page.mouse.move(...await center(from));
  await page.mouse.down();
  await page.mouse.move(...(Array.isArray(to) ? to : await center(to)), {steps: 5});
  await page.mouse.up();
};

const load = async code => {
  await page.evaluate(() => { document.querySelector('details').open = true; });
  await page.fill('#code', code);
  await page.click('#load');
};

// 示例直接给出摆法；方向和游戏一致：入口左下，女王右上
await page.goto(url);
await page.waitForSelector('#out li');
assert.equal(await page.locator('#steps li').count(), 6, '示例 6 张卡都有步骤');
const [gate, queen] = [await center(at(76)), await center(at(4))];
assert.ok(gate[0] < queen[0] && gate[1] > queen[1]);
assert.match(await cell(76).evaluate(e => getComputedStyle(e).borderTopWidth), /^0/);
const ms = await page.evaluate(async () => {
  document.querySelector('#back').click();
  const t = performance.now();
  document.querySelector('#main').click();
  while (!document.querySelector('#out li')) await new Promise(r => setTimeout(r, 5));
  return performance.now() - t;
});
console.log(`6 张卡求解 ${ms.toFixed(0)} 毫秒`);
assert.ok(ms < 5000);
assert.match(await page.locator('#out').innerText(), /开神庙前用纹章\s*[\s\S]*华塔洛蒂的纹章/);
assert.equal(await page.locator('#board .lock').count(), 1);
await shot('1-place');

// 放好了 → 标坍塌 → 下一轮
assert.match(await main.innerText(), /照着放好了/);
await main.click();
assert.match(await main.innerText(), /一格没塌/);
assert.equal(await page.locator('#bag button').count(), 0, '用掉的纹章扣掉了');
const stops = await page.locator('#route [data-c]').evaluateAll(l => l.map(e => e.dataset.c));
assert.ok(stops.length >= 10 && new Set(stops).size === stops.length, '每间只列一次');
assert.equal(await cell(+stops[0]).locator('i').innerText(), '1');
assert.equal(await page.locator('#links .walk').count(), 1);
await shot('5-route');
await cell(57).click(); // 指挥官夹在护卫间和通路中间，应变成通路
assert.equal(await text(57), '通路，已塌');
await cell(56).click(); // 最边上的护卫间，直接没了
assert.equal(await text(56), '空，已塌');
assert.match(await main.innerText(), /塌了 2 格/);
assert.equal(await page.locator('#links .walk').count(), 0, '标坍塌时走法收起');
assert.ok(await page.locator('#route').isHidden());
await shot('2-collapse');
await cell(57).click();
assert.equal(await text(57), '空，已塌', '再点一次改成空格');
await cell(57).click();
assert.match(await text(57), /指挥/, '再点一次恢复');
// 点错了：进“改棋盘”改，改过的不算坍塌
const before = await main.innerText();
await page.click('#edit');
assert.ok(await page.locator('#have').isVisible() && await page.locator('#hand').isHidden());
await drag('#brush [data-k="vault"]', at(56));
assert.equal(await text(56), '封印宝库', '塌掉的格子换成宝库');
await drag(at(56), at(55));
assert.equal(await text(56), '空');
await shot('9-edit');
await drag(at(55), [1350, 10]);
assert.equal(await text(55), '空');
await page.click('#undo');
await page.click('#undo');
await page.click('#undo');
assert.equal(await text(56), '空，已塌', '撤销回到改之前');
await main.click();
assert.equal(await main.innerText(), before);
await page.click('#edit');
await drag('#brush [data-k="vault"]', at(55));
await main.click();
assert.equal(await main.innerText(), before, '加的房间不算坍塌');
await cell(55).click();
assert.equal(await text(55), '空，已塌', '加的房间也能标坍塌');
await page.click('#undo');
await page.click('#undo');
await page.reload();
await page.waitForFunction(() => document.querySelectorAll('#board button').length === 81);
assert.match(await main.innerText(), /塌了 1 格/, '刷新后还在标坍塌这一步');
await main.click();
assert.equal(await text(56), '空');
assert.equal(await page.locator('#hand button').count(), 0, '新一轮手牌是空的');
const code = await page.inputValue('#code');

// 杀建筑师 → 放奖励房 → 下一轮把路接过去
await load('.........\n.........\n....A....\n....│....\n....│....\n....│....\n....│....\n....│....\n....│....\n手牌 ──g');
await main.click();
await page.waitForSelector('#out li');
assert.match(await page.locator('#out').innerText(), /能打建筑师/);
await main.click();
assert.ok(await page.locator('#rewards').isHidden());
await page.click('#killed');
assert.equal(await text(22), '空，已塌', '建筑师搬走了');
await page.click('#rewardlist [data-k="currency"]');
const digit = i => cell(i).locator('.t').innerText();
assert.equal(await digit(69), '1', '隔一格，铺一张路就到');
assert.ok(await cell(69).evaluate(e => e.classList.contains('best')));
assert.equal(await digit(68), '', '贴着路的不推荐');
await shot('7-spots');
await cell(9).click();
assert.match(await text(9), /通货/);
await drag('#rewardlist [data-k="access"]', at(17));
assert.match(await text(17), /谒见/);
await drag('#rewardlist [data-k="architect"]', at(20));
assert.match(await text(20), /建筑/);
await shot('4-rewards');
await page.click('#killed');
assert.match(await text(22), /建筑/, '取消后恢复');
assert.equal(await text(9), '空');
await page.click('#undo');
assert.match(await text(9), /通货/, '撤销能找回');
await main.click();
assert.match(await text(9), /通货/, '没连上的奖励房留到下一轮');
await load('.........\n.........\n.........\n.........\n.........\n.........\n....│....\n....│.1..\n....│....\n手牌 ─');
await main.click();
await page.waitForSelector('#out li');
assert.match(await page.locator('#out').innerText(), /连通琪莎拉的宝库[\s\S]*拿奖励，离开就塌/);
await main.click();
assert.equal(await text(69), '空，已塌', '拿过的奖励房自动标塌');
await main.click();

// 谒见厅和女王都接通：女王排最后
await load('....│....\n....│K...\n....│....\n....│....\n....│....\n....│....\n....│....\n...v│....\n....│....\n手牌 g');
await main.click();
await page.waitForSelector('#out li');
await main.click();
const order = await page.locator('#route .stops').innerText();
assert.ok(order.indexOf('谒见厅') > 0 && order.indexOf('阿兹里') > order.indexOf('谒见厅'), order);
await shot('6-queen');
await main.click();

// 一手放不下的牌：建议重掷，点了就清空手牌
await load('.........\n.........\n.........\n.........\n.........\n.........\n.........\n.........\n....│....\n手牌 eee\n纹章 RS+l');
await main.click();
await page.waitForSelector('#reroll');
await shot('8-medals');
await page.click('#reroll');
assert.equal(await page.locator('#hand button').count(), 0);
assert.equal(await page.locator('#bag button').count(), 2);

// 从空棋盘开始
await page.click('#clear');
await page.click('#roads [data-k="│"]');
await cell(76).click();
await cell(67).click();
await page.click('#brush [data-k="altar"]');
await cell(66).click();
await cell(66).click();
await page.click('#info [data-v="3"]');
assert.match(await text(66), /3 级/);
await page.click('#cards [data-k="thaum"]');
await page.click('#cards [data-k="corrupt"]');
await page.click('#cardroads [data-k="┐"]');
assert.equal(await page.locator('#hand button').count(), 3);
await page.click('#meds [data-k="up"]');
await page.click('#meds [data-k="add"]');
await page.click('#medrooms [data-k="golem"]');
assert.ok(await page.locator('#medrooms').isHidden(), '选完房间就收起');
await page.click('#meds [data-k="reroll"]');
assert.equal(await page.locator('#bag button').count(), 3);
assert.match(await page.inputValue('#code'), /纹章 U\+wR/);
await shot('3-pick');
await load(await page.inputValue('#code'));
assert.equal(await page.locator('#bag button').count(), 3, '存档码带纹章');
for (const _ of [1, 2, 3]) await page.click('#bag button >> nth=0');
await page.click('#hand button >> nth=2');
await page.click('#cardroads [data-k="┐"]');

await main.click();
await page.waitForSelector('#out li');
await page.click('#back');
await page.click('#undo');
assert.equal(await page.locator('#hand button').count(), 2, '撤销最后一张卡');

// 拖动：放上棋盘、挪动并保留等级、交换、进手牌、拖出删除
await drag('#brush [data-k="smithy"]', at(68));
assert.match(await text(68), /铁匠/);
await drag(at(66), at(58));
assert.equal(await text(58), '牺牲祭坛 3 级', '挪动后等级还在');
assert.equal(await text(66), '空');
await drag(at(58), at(68));
assert.match(await text(68), /祭坛/);
assert.match(await text(58), /铁匠/, '拖到有房间的格子就交换');
await drag('#cards [data-k="golem"]', '#hand');
assert.equal(await page.locator('#hand button').count(), 3, '只加一张，不会连带触发点击');
await drag('#hand button >> nth=2', at(59));
assert.match(await text(59), /魔像/);
assert.equal(await page.locator('#hand button').count(), 2);
await drag(at(59), [1350, 10]);
assert.equal(await text(59), '空', '拖出棋盘就删掉');
await cell(68).click();
assert.match(await page.locator('#info').innerText(), /牺牲祭坛/, '拖动后点击照常');

// 存档码：坏的报错；自己的能读回；旧格式能读，并提示通路要重选
await load('乱写');
assert.match(await page.locator('#msg').innerText(), /读不了/);
await load(code);
assert.equal(await page.inputValue('#code'), code);
await load('....Z....\n.........\n.........\n.........\n.........\n...ppg...\n....ppg..\n...gp....\n....E....\n手牌 pptslw');
assert.match(await page.locator('#msg').innerText(), /2 张旧格式的通路/);
assert.equal(await page.locator('#hand button').count(), 4);
assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), '没有横向滚动');
assert.deepEqual(await page.evaluate(() => [...document.images].filter(i => i.complete && !i.naturalWidth).map(i => i.src)), [], '图标都能加载');
assert.deepEqual(errors, []);
await browser.close();
console.log('冒烟测试通过');
