import { zipTextFiles } from './zip.js';

const archiveName = 'php-semantic-highlighting-custom.zip';
const themeName = 'PhpStorm PHP Dark (Custom)';
const themeFile = 'themes/phpstorm-php-dark-custom.theme.json';
const annotationToken = '--syn-annotation';
const manifest = `id = "local.php-semantic-highlighting-colors"
name = "${themeName}"
version = "1.0.0"
description = "Local color settings for PHP Semantic Highlighting."
engines.openidea = "^1.0"
categories = ["themes"]

[[contributes.themes]]
path = "${themeFile}"
`;

const color = document.getElementById('color');
const hex = document.getElementById('hex');
const argument = document.getElementById('argument');
const exportButton = document.getElementById('export');
const status = document.getElementById('status');
let baseTheme;

function preview() {
  hex.value = color.value.toUpperCase();
  argument.style.color = color.value;
}

openidea.onMessage((text) => {
  if (baseTheme) return;
  try {
    const theme = JSON.parse(text);
    if (!/^#[0-9a-f]{6}$/i.test(theme.tokens[annotationToken])) throw new Error('Invalid theme color');
    baseTheme = theme;
    color.value = baseTheme.tokens[annotationToken];
    preview();
    color.disabled = false;
    exportButton.disabled = false;
  } catch {
    status.textContent = 'Could not load the bundled theme. Close this dialog and try again.';
  }
});
openidea.postMessage('get-theme');

color.addEventListener('input', preview);
exportButton.addEventListener('click', async () => {
  exportButton.disabled = true;
  try {
    const theme = {
      ...baseTheme,
      id: 'phpstorm-php-dark-custom',
      name: themeName,
      tokens: { ...baseTheme.tokens, [annotationToken]: color.value },
    };
    const path = await openidea.saveFile({
      name: archiveName,
      data: zipTextFiles({ 'plugin.toml': manifest, [themeFile]: JSON.stringify(theme, null, 2) + '\n' }),
      filters: [{ name: 'OpenIDEA theme package', extensions: ['zip'] }],
    });
    if (path) status.textContent = 'Theme saved. Install the ZIP from Settings → Plugins and select PhpStorm PHP Dark (Custom).';
  } catch {
    status.textContent = 'Could not save the theme. Choose a writable location and try again.';
  } finally {
    exportButton.disabled = false;
  }
});
