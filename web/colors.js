import { zipTextFiles } from './zip.js';

const archiveName = 'php-semantic-highlighting-custom.zip';
const themeName = 'PhpStorm PHP Dark (Custom)';
const themeFile = 'themes/phpstorm-php-dark-custom.theme.json';
const palette = [
  ['--syn-decorator', 'Attributes'],
  ['--syn-annotation', 'Named arguments'],
  ['--syn-param', 'Parameters, promoted properties, and $this'],
  ['--syn-property', 'Property accesses'],
  ['--syn-php-variable', 'Local variables'],
  ['--syn-constant', 'Constants and enum cases'],
  ['--syn-builtin-type', 'Built-in types, casts, and keywords'],
  ['--syn-php-function-call', 'Function calls and imports'],
  ['--syn-doc-comment-tag-value', 'PHPDoc parameter names'],
  ['--bg-editor', 'Editor background'],
  ['--bg-editor-gutter', 'Gutter background'],
  ['--bg-current-line', 'Current line background'],
];
const hexColor = /^#[0-9a-f]{6}$/i;
const manifest = `id = "local.php-semantic-highlighting-colors"
name = "${themeName}"
version = "1.0.0"
description = "Local color settings for PHP Semantic Highlighting."
engines.openidea = "^1.0"
categories = ["themes"]

[[contributes.themes]]
path = "${themeFile}"
`;

const form = document.querySelector('form');
const fieldset = document.getElementById('palette');
const colors = document.getElementById('colors');
const preview = document.querySelector('.preview');
const exportButton = document.getElementById('export');
const resetButton = document.getElementById('reset');
const status = document.getElementById('status');
const controls = new Map();
let baseTheme;

function showColor(token, value) {
  const { picker, text } = controls.get(token);
  picker.value = value;
  text.value = value.toUpperCase();
  preview.style.setProperty(token, value);
}

for (const [token, label] of palette) {
  const row = document.createElement('div');
  row.className = 'color-row';
  const caption = document.createElement('label');
  caption.htmlFor = `${token}-picker`;
  caption.textContent = label;
  const picker = document.createElement('input');
  picker.type = 'color';
  picker.id = caption.htmlFor;
  const text = document.createElement('input');
  text.type = 'text';
  text.setAttribute('aria-label', `${label} hex`);
  text.pattern = '#[0-9a-fA-F]{6}';
  text.maxLength = 7;
  text.required = true;
  text.spellcheck = false;
  row.append(caption, picker, text);
  colors.append(row);
  controls.set(token, { picker, text });

  picker.addEventListener('input', () => showColor(token, picker.value));
  text.addEventListener('input', () => {
    if (hexColor.test(text.value)) {
      picker.value = text.value;
      preview.style.setProperty(token, picker.value);
    }
  });
}

for (const sample of preview.querySelectorAll('[data-color]')) {
  sample.style.color = `var(${sample.dataset.color})`;
}

openidea.onMessage((text) => {
  if (baseTheme) return;
  try {
    const theme = JSON.parse(text);
    if (!palette.every(([token]) => hexColor.test(theme.tokens[token]))) throw new Error('Invalid theme colors');
    baseTheme = theme;
    for (const [token, value] of Object.entries(theme.tokens)) preview.style.setProperty(token, value);
    for (const [token] of palette) showColor(token, theme.tokens[token]);
    fieldset.disabled = false;
    exportButton.disabled = false;
    resetButton.disabled = false;
  } catch {
    status.textContent = 'Could not load the bundled theme. Close this dialog and try again.';
  }
});
openidea.postMessage('get-theme');

resetButton.addEventListener('click', () => {
  for (const [token] of palette) showColor(token, baseTheme.tokens[token]);
  status.textContent = 'Default colors restored.';
});

form.addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!baseTheme || exportButton.disabled) return;
  exportButton.disabled = true;
  try {
    const tokens = { ...baseTheme.tokens };
    for (const [token, { text }] of controls) tokens[token] = text.value.toLowerCase();
    const theme = {
      ...baseTheme,
      id: 'phpstorm-php-dark-custom',
      name: themeName,
      tokens,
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
