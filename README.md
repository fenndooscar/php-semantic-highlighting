# PHP Semantic Highlighting

PHP syntax highlighting for OpenIDEA 0.1.57 with a bundled **PhpStorm PHP Dark** theme. The palette was compared with PhpStorm's **Islands Dark**. The provider parses the current PHP editor buffer, including unsaved edits. It requires no additional permissions and makes no network requests.

## Installation

1. In OpenIDEA, open **Settings → Plugins**, choose **Install Plugin from Package File…** from the gear menu, and select `fenndooscar.php-semantic-highlighting-0.1.4.oiplugin`.
2. In **Settings → Appearance & Behavior → Appearance → Theme**, choose **PhpStorm PHP Dark**.
3. In **Settings → Editor → Color Scheme**, select **Theme default**. An explicit color scheme, such as **Dark PHP** from version 0.1.1, overrides the bundled theme's colors.
4. Reopen a PHP file. For WSL projects, OpenIDEA loads the plugin on the WSL side automatically.

The marketplace package uses the publisher ID `fenndooscar.php-semantic-highlighting`. If you installed an earlier local build under `php.semantic-highlighting`, disable it so that only one provider contributes PHP tokens.

## Palette

| PHP element | Color |
| --- | --- |
| Editor background | `#191A1C` |
| Attribute names and brackets | `#B3AE60` |
| Named argument labels and their colons | `#467CDA` |
| Local variables, `$this`, regular parameters, and promoted property declarations | `#9876AA` |
| Object property accesses | `#C77DBB` |
| Class constants and enum cases | `#9876AA`, italic |
| Built-in types, casts, `readonly`, `isset`, and `instanceof` | `#CF8E6D` |
| Function calls and imports | `#57AAF7` |

OpenIDEA 0.1.57 uses the `Macro` style for this plugin's named argument tokens, so their color can differ from `Parameter`. The theme applies editor-wide, and other languages share some of its styles, including macros and parameters. PHPDoc types retain the comment color. The IDE controls inlay hints, diagnostics, and other interface details.

## Building

Install Rust through `rustup`, a native C compiler for the tests, and `openidea-plugin` from [OpenIDEA 0.1.57](https://github.com/l0ng-ai/openidea/releases/tag/v0.1.57). The WASM build also needs Clang with `wasm32-wasip2` support and the [WASI SDK sysroot](https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-30). This example uses PowerShell and assumes `clang` is in `PATH`.

```powershell
$env:CC_wasm32_wasip2 = 'clang'
$env:WASI_SYSROOT = 'C:\path\to\wasi-sysroot-30.0'
rustup target add wasm32-wasip2
cargo test --locked
openidea-plugin build
openidea-plugin check
openidea-plugin pack --out dist/fenndooscar.php-semantic-highlighting-0.1.4.oiplugin
openidea-plugin check dist/fenndooscar.php-semantic-highlighting-0.1.4.oiplugin
```

Use [the PHP sample](examples/OpenIdeaPhpHighlightingProbe.php) for a manual check.

## Marketplace publishing

Pack from the source for the release tag. Pass `--publisher fenndooscar --key <publisher-key-file>` to `openidea-plugin pack` to sign the package with the publisher's Ed25519 key. For a first release, `openidea-plugin keygen <publisher-key-file>` creates the key and prints its public part. Keep the private file outside the repository and reuse it for updates.

Attach the signed `.oiplugin` to the `v0.1.4` GitHub release. Submit `publishers/fenndooscar.toml` and `plugins/fenndooscar.php-semantic-highlighting.toml` to the [OpenIDEA community registry](https://github.com/l0ng-ai/openidea-plugins). The publisher entry records the owner and public key. The plugin entry records the public repository, release asset URL, and SHA-256 of the signed package.

## License

[Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for bundled dependency notices.
