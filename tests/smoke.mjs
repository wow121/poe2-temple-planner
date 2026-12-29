// 用真浏览器打开构建好的网页走一遍主流程，并留截图。
import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {mkdirSync} from 'node:fs';
const url = process.argv[2] ?? 'http://localhost:8000/';
mkdirSync('shots', {recursive: true});
const browser = await chromium.launch();
for (const [name, width, height] of [['desktop', 1280, 1000]]) {
  const page = await browser.newPage({viewport: {width, height}});
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => m.type() === 'error' && !m.text().includes('404') && errors.push(m.text()));
  const cell = i => page.locator(`#board [data-i="${i}"]`);
  await page.goto(url);
  await page.waitForSelector('#out li');
  assert.equal(await page.locator('#out li').count(), 6, '示例 6 张卡都有步骤');
  await page.screenshot({path: `shots/${name}-demo.png`, fullPage: true});
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), '没有横向滚动');

  // 采纳方案，手牌清空，刷新后棋盘还在
  await page.click('#apply');
  assert.equal(await page.locator('#hand button').count(), 0);
  const code = await page.inputValue('#code');
  await page.reload();
  await page.waitForFunction(() => document.querySelectorAll('#board button').length === 81);
  assert.equal(await page.inputValue('#code'), code, '刷新后棋盘不丢');

  // 从空棋盘开始：画路、选卡、求解、改等级、撤销
  await page.click('#clear');
  await page.click('#brush [data-k="path"]');
  await cell(67).click();
  await page.click('#brush [data-k="altar"]');
  await cell(66).click();
  await cell(66).click();
  await page.click('#info [data-v="3"]');
  assert.match(await cell(66).innerText(), /3级/);
  await page.click('#cards [data-k="thaum"]');
  await page.click('#cards [data-k="corrupt"]');
  await page.click('#go');
  await page.waitForSelector('#out li');
  assert.equal(await page.locator('#out li').count(), 2);
  await page.screenshot({path: `shots/${name}-custom.png`, fullPage: true});
  await page.click('#back');
  await page.click('#undo');
  assert.equal(await page.locator('#hand button').count(), 1, '撤销最后一张卡');

  // 拖动：放上棋盘、挪动并保留等级、交换、进手牌、拖出删除
  const drag = async (from, to) => {
    const center = async t => { const b = await page.locator(t).boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
    await page.mouse.move(...await center(from));
    await page.mouse.down();
    await page.mouse.move(...(Array.isArray(to) ? to : await center(to)), {steps: 5});
    await page.mouse.up();
  };
  const at = i => `#board [data-i="${i}"]`;
  await drag('#brush [data-k="smithy"]', at(68));
  assert.match(await cell(68).innerText(), /铁匠/);
  await drag(at(66), at(58));
  assert.match(await cell(58).innerText(), /祭坛\s*3级/, '挪动后等级还在');
  assert.equal(await cell(66).innerText(), '');
  await drag(at(58), at(68));
  assert.match(await cell(68).innerText(), /祭坛/);
  assert.match(await cell(58).innerText(), /铁匠/, '拖到有房间的格子就交换');
  await drag('#cards [data-k="golem"]', '#hand');
  assert.equal(await page.locator('#hand button').count(), 2, '只加一张，不会连带触发点击');
  await drag('#hand button >> nth=1', at(59));
  assert.match(await cell(59).innerText(), /魔像/);
  assert.equal(await page.locator('#hand button').count(), 1);
  await drag(at(59), [1270, 20]);
  assert.equal(await cell(59).innerText(), '', '拖出棋盘就删掉');
  await drag(at(68), at(76));
  assert.match(await cell(76).innerText(), /入口/, '入口不能被盖掉');
  await cell(68).click();
  assert.match(await page.locator('#info').innerText(), /牺牲祭坛/, '拖动后点击照常');

  // 存档码：坏的报错，好的能读回
  await page.click('details summary >> nth=0');
  await page.fill('#code', '乱写');
  await page.click('#load');
  assert.match(await page.locator('#msg').innerText(), /读不了/);
  await page.fill('#code', code);
  await page.click('#load');
  assert.equal(await page.inputValue('#code'), code);
  assert.deepEqual(errors, []);
  await page.close();
}
await browser.close();
console.log('冒烟测试通过');
