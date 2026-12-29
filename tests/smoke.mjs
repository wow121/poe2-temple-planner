// 用真浏览器打开构建好的网页走一遍主流程，并留截图。
import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {mkdirSync} from 'node:fs';
const url = process.argv[2] ?? 'http://localhost:8000/';
mkdirSync('shots', {recursive: true});
const browser = await chromium.launch();
for (const [name, width, height] of [['desktop', 1280, 900], ['phone', 360, 740]]) {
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
