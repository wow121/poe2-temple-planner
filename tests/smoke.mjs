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
page.on('console', m => m.type() === 'error' && !m.text().includes('404') && errors.push(m.text()));
const at = i => `#board [data-i="${i}"]`;
const cell = i => page.locator(at(i));
const text = async i => (await cell(i).innerText()).replace(/\s/g, '');
const main = page.locator('#main');
const shot = name => page.screenshot({path: `shots/${name}.png`, fullPage: true});
const center = async t => { const b = await page.locator(t).boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
const drag = async (from, to) => {
  await page.mouse.move(...await center(from));
  await page.mouse.down();
  await page.mouse.move(...(Array.isArray(to) ? to : await center(to)), {steps: 5});
  await page.mouse.up();
};

// 示例直接给出摆法；方向和游戏一致：入口左下，女王右上
await page.goto(url);
await page.waitForSelector('#out li');
assert.equal(await page.locator('#out li').count(), 6, '示例 6 张卡都有步骤');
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
await shot('1-place');

// 放好了 → 标坍塌 → 下一轮
assert.match(await main.innerText(), /照着放好了/);
await main.click();
assert.match(await main.innerText(), /一格没塌/);
await cell(57).click(); // 指挥官夹在护卫间和通路中间，应变成通路
assert.equal(await text(57), '路');
await cell(56).click(); // 最边上的护卫间，直接没了
assert.equal(await text(56), '塌');
assert.match(await main.innerText(), /塌了 2 格/);
await shot('2-collapse');
await cell(57).click();
assert.equal(await text(57), '塌', '再点一次改成空格');
await cell(57).click();
assert.match(await text(57), /指挥/, '再点一次恢复');
await page.reload();
await page.waitForFunction(() => document.querySelectorAll('#board button').length === 81);
assert.match(await main.innerText(), /塌了 1 格/, '刷新后还在标坍塌这一步');
await main.click();
assert.equal(await text(56), '');
assert.equal(await page.locator('#hand button').count(), 0, '新一轮手牌是空的');
const code = await page.inputValue('#code');

// 从空棋盘开始
await page.click('#clear');
await page.click('#roads [data-k="│"]');
await cell(76).click();
await cell(67).click();
await page.click('#brush [data-k="altar"]');
await cell(66).click();
await cell(66).click();
await page.click('#info [data-v="3"]');
assert.match(await text(66), /3级/);
await page.click('#cards [data-k="thaum"]');
await page.click('#cards [data-k="corrupt"]');
await page.click('#cardroads [data-k="┐"]');
assert.equal(await page.locator('#hand button').count(), 3);
await shot('3-pick');
await main.click();
await page.waitForSelector('#out li');
await page.click('#back');
await page.click('#undo');
assert.equal(await page.locator('#hand button').count(), 2, '撤销最后一张卡');

// 拖动：放上棋盘、挪动并保留等级、交换、进手牌、拖出删除
await drag('#brush [data-k="smithy"]', at(68));
assert.match(await text(68), /铁匠/);
await drag(at(66), at(58));
assert.equal(await text(58), '祭坛3级', '挪动后等级还在');
assert.equal(await text(66), '');
await drag(at(58), at(68));
assert.match(await text(68), /祭坛/);
assert.match(await text(58), /铁匠/, '拖到有房间的格子就交换');
await drag('#cards [data-k="golem"]', '#hand');
assert.equal(await page.locator('#hand button').count(), 3, '只加一张，不会连带触发点击');
await drag('#hand button >> nth=2', at(59));
assert.match(await text(59), /魔像/);
assert.equal(await page.locator('#hand button').count(), 2);
await drag(at(59), [1350, 10]);
assert.equal(await text(59), '', '拖出棋盘就删掉');
await cell(68).click();
assert.match(await page.locator('#info').innerText(), /牺牲祭坛/, '拖动后点击照常');

// 存档码：坏的报错；自己的能读回；旧格式能读，并提示通路要重选
await page.click('details summary >> nth=0');
await page.fill('#code', '乱写');
await page.click('#load');
assert.match(await page.locator('#msg').innerText(), /读不了/);
await page.fill('#code', code);
await page.click('#load');
assert.equal(await page.inputValue('#code'), code);
await page.fill('#code', '....Z....\n.........\n.........\n.........\n.........\n...ppg...\n....ppg..\n...gp....\n....E....\n手牌 pptslw');
await page.click('#load');
assert.match(await page.locator('#msg').innerText(), /2 张旧格式的通路/);
assert.equal(await page.locator('#hand button').count(), 4);
assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), '没有横向滚动');
assert.deepEqual(errors, []);
await browser.close();
console.log('冒烟测试通过');
