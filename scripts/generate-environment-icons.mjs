import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { copyFile, mkdtemp, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const web = path.resolve(root, '../wt-media-cloud/web');
const require = createRequire(path.join(web, 'package.json'));
const { chromium } = require('playwright');
const { parse } = require('vue/compiler-sfc');
const component = await readFile(path.join(web, 'src/shared/ui/BrandLogo.vue'), 'utf8');
const tokens = await readFile(path.join(web, 'src/styles/design-token.css'), 'utf8');
const browser = await chromium.launch({ headless: true, channel: 'chrome' });
const staging = await mkdtemp(path.join(tmpdir(), 'qifei-icons-'));
try {
  const page = await browser.newPage({ viewport: { width: 1024, height: 1024 } });
  await page.setContent(`<style>${tokens}</style>${parse(component).descriptor.template.content}`);
  const mark = await page.locator('.brand-logo__mark svg').evaluate(svg => {
    const styles = getComputedStyle(svg);
    const token = name => styles.getPropertyValue(name).trim();
    for (const shape of svg.children) {
      shape.setAttribute('fill', getComputedStyle(shape).fill);
    }
    return {
      background: svg.querySelector('rect').outerHTML,
      wings: Array.from(svg.querySelectorAll('path'), shape => shape.outerHTML).join('\n'),
      badge: token('--wt-shell-env-bg'),
      label: token('--wt-shell-env-text'),
    };
  });
  for (const env of ['', 'dev', 'test']) {
    const folder = path.join(root, 'src-tauri/icons', env);
    const badge = env.toUpperCase();
    const content = env ? `<g transform="translate(7 -2) scale(.86)">${mark.wings}</g>
<rect x="18" y="72" width="64" height="25" rx="7" fill="${mark.badge}"/>
<text x="50" y="91" text-anchor="middle" fill="${mark.label}" font-family="Arial,sans-serif" font-weight="bold" font-size="18" letter-spacing=".6">${badge}</text>` : mark.wings;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" role="img" aria-label="起飞${env ? ' ' + badge : ''}">
${mark.background}
${content}
</svg>\n`;
    const source = path.join(staging, 'source.png');
    const output = path.join(staging, 'icons');
    await page.setContent(`<style>body{margin:0;background:transparent}svg{display:block;width:1024px;height:1024px}</style>${svg}`);
    await page.locator('svg').screenshot({ path: source, omitBackground: true });
    execFileSync('cargo', ['tauri', 'icon', source, '--output', output], { cwd: root });
    await writeFile(path.join(folder, 'brand-mark.svg'), svg);
    for (const file of await readdir(output, { withFileTypes: true })) {
      if (file.isFile()) await copyFile(path.join(output, file.name), path.join(folder, file.name));
    }
  }
} finally {
  await browser.close();
  await rm(staging, { recursive: true });
}
