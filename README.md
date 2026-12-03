# PHP Semantic Highlighting

PHP syntax highlighting for OpenIDEA 0.1.57 with a bundled **PhpStorm PHP Dark** theme. The palette was compared with PhpStorm's **Islands Dark**. The provider parses the current PHP editor buffer, including unsaved edits. It requires no additional permissions and makes no network requests.

## Installation

1. Download the `-local.zip` package from [GitHub Releases](https://github.com/fenndooscar/php-semantic-highlighting/releases/latest). In OpenIDEA, open **Settings → Plugins**, choose **Install Plugin from Package File…** from the gear menu, and select the ZIP. It is the standalone package for installations where OpenIDEA does not yet know the publisher.
2. In **Settings → Appearance & Behavior → Appearance → Theme**, choose **PhpStorm PHP Dark**.
3. In **Settings → Editor → Color Scheme**, select **Theme default**. An explicit color scheme, such as **Dark PHP** from version 0.1.1, overrides the bundled theme's colors.
4. Reopen a PHP file. For WSL projects, OpenIDEA loads the plugin on the WSL side automatically.

The marketplace plugin ID is `fenndooscar.php-semantic-highlighting`. If you installed an earlier local build under `php.semantic-highlighting`, disable it so that only one provider contributes PHP tokens.

## Palette

| PHP element | Color |
| --- | --- |
| Editor background | `#191A1C` |
| Attribute names and brackets | `#B3AE60` |
| Named argument labels and their colons | `#467CDA` |
| Local variables | `#9876AA` |
| `$this`, regular parameters, and promoted property declarations | `#9876AA` |
| Object property accesses | `#C77DBB` |
| Class constants and enum cases | `#9876AA`, italic |
| Built-in types, casts, `readonly`, `isset`, and `instanceof` | `#CF8E6D` |
| Function calls and imports | `#57AAF7` |
| PHPDoc parameter names | `#9876AA`, italic |
| Gutter background | `#191A1C` |
| Current line background | `#1F2024` |

OpenIDEA 0.1.57 uses the `Macro` style for this plugin's named argument tokens, so their color can differ from `Parameter`. The theme applies editor-wide, and other languages share some of its styles, including macros and parameters. PHPDoc types retain the comment color. The IDE controls inlay hints, diagnostics, and other interface details.

## Custom highlighting colors

1. In **Settings → Plugins → PHP Semantic Highlighting → Colors**, choose **Customize PHP Highlighting Colors…**. You can also find **Customize PHP Highlighting Colors** in Find Action.
2. Set any color with its picker or `#RRGGBB` field. The PHP preview updates immediately. Click **Export Theme…** to save `php-semantic-highlighting-custom.zip`.
3. Use **Settings → Plugins → Install Plugin from Package File…** to install the ZIP. It contains a local, unsigned theme with no executable code. Select **PhpStorm PHP Dark (Custom)** in **Settings → Appearance & Behavior → Appearance → Theme** and keep **Theme default** as the editor color scheme.

OpenIDEA 0.1.57 reads the palette from the selected theme. To change it again, export and install a new copy. The dialog starts with the bundled defaults. OpenIDEA shares the `Parameter` style across ordinary parameters, promoted property declarations, and `$this`.

## Building

Install Rust through `rustup`, a native C compiler for the tests, and `openidea-plugin` from [OpenIDEA 0.1.57](https://github.com/l0ng-ai/openidea/releases/tag/v0.1.57). The WASM build also needs Clang with `wasm32-wasip2` support and the [WASI SDK sysroot](https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-30). This example uses PowerShell and assumes `clang` is in `PATH`.

```powershell
$env:CC_wasm32_wasip2 = 'clang'
$env:WASI_SYSROOT = 'C:\path\to\wasi-sysroot-30.0'
rustup target add wasm32-wasip2
cargo test --locked
openidea-plugin build
openidea-plugin check
openidea-plugin pack --out dist/fenndooscar.php-semantic-highlighting-0.1.7-local.zip
openidea-plugin check dist/fenndooscar.php-semantic-highlighting-0.1.7-local.zip
```

Use [the PHP sample](examples/OpenIdeaPhpHighlightingProbe.php) for a manual check.

## Releases

GitHub Actions runs the Rust tests and checks the WASM package on pull requests and pushes to `main`. To publish a release, update the version in `plugin.toml`, `Cargo.toml`, and `Cargo.lock`, then push a matching tag such as `v0.1.7`.

The workflow signs the marketplace `.oiplugin` with the `OPENIDEA_PUBLISHER_KEY` Actions secret and publishes it alongside an unsigned standalone ZIP and their SHA-256 checksums. Set the secret to the contents of the private key from `openidea-plugin keygen`. Reuse that key for updates.

To list a release in the OpenIDEA marketplace, submit `publishers/fenndooscar.toml` and `plugins/fenndooscar.php-semantic-highlighting.toml` to the [OpenIDEA community registry](https://github.com/l0ng-ai/openidea-plugins). Use the signed `.oiplugin` URL and checksum in the plugin entry.

## License

[Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for bundled dependency notices.
