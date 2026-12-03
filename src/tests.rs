use super::*;

fn document(source: &str) -> Document {
    Document {
        path: "/project/example.php".into(),
        language: "php".into(),
        text: source.into(),
        ..Document::default()
    }
}

fn token(kind: TokenKind, line: u32, column: u32, length: u32) -> SemanticToken {
    SemanticToken::new(
        Range {
            start: Position::new(line, column),
            end: Position::new(line, column + length),
        },
        kind,
    )
}

fn keyword(line: u32, column: u32, length: u32) -> SemanticToken {
    token(TokenKind::Type, line, column, length).modifier(TokenModifier::DefaultLibrary)
}

#[test]
fn exact_utf16_ranges_and_token_kinds() {
    let source = r"<?php
/* 🐘 */ #[\Meta\ExampleCaption('demo_value'), ExampleTag(labelName: 'sample')]
final class Demo {
    public function __CONSTRUCT(
        #[Mark] private readonly int $id,
        protected string &$ref, string $regular,
    ) {}
    public function run(string $ordinary): void {
        $this?->send(message: $ordinary); Demo::create(value: $ordinary);
        new Other(mode: 1);
    }
}";
    for source in [source.to_owned(), source.replace('\n', "\r\n")] {
        assert_eq!(
            PhpHighlighting::default().semantic_tokens(&document(&source)),
            [
                token(TokenKind::Decorator, 1, 9, 2),   // #[
                token(TokenKind::Decorator, 1, 11, 20), // \Meta\ExampleCaption
                token(TokenKind::Decorator, 1, 47, 10), // ExampleTag
                token(TokenKind::Macro, 1, 58, 10),     // labelName:
                token(TokenKind::Decorator, 1, 78, 1),  // ]
                token(TokenKind::Decorator, 4, 8, 2),   // #[
                token(TokenKind::Decorator, 4, 10, 4),  // Mark
                token(TokenKind::Decorator, 4, 14, 1),  // ]
                keyword(4, 24, 8),                      // readonly
                keyword(4, 33, 3),                      // int
                token(TokenKind::Parameter, 4, 37, 3),  // $id
                keyword(5, 18, 6),                      // string
                token(TokenKind::Parameter, 5, 26, 4),  // $ref
                keyword(5, 32, 6),                      // string
                keyword(7, 24, 6),                      // string
                keyword(7, 43, 4),                      // void
                token(TokenKind::Parameter, 8, 8, 5),   // $this
                token(TokenKind::Macro, 8, 21, 8),      // message:
                token(TokenKind::Macro, 8, 55, 6),      // value:
                token(TokenKind::Macro, 9, 18, 5),      // mode:
            ]
        );
    }
}

#[test]
fn other_php_syntax_stays_untouched() {
    let source = r##"<?php
// #[ExampleCaption(label: 'comment')]
$literal = "#[ExampleCaption(label: 'string')]";
$keys = ['label' => 1];
label:
run(label);
run($condition ? label : fallback);
function __construct(public $notAMethod) {}
class Demo {
    public function __construct($ordinary) {}
    public function run(public $notAConstructor) {}
}
"##;
    assert_eq!(
        PhpHighlighting::default().semantic_tokens(&document(source)),
        [
            token(TokenKind::Function, 5, 0, 3),
            token(TokenKind::Function, 6, 0, 3),
        ]
    );
}

#[test]
fn uses_the_latest_buffer_during_an_unfinished_call() {
    let mut plugin = PhpHighlighting::default();
    let mut doc = document("<?php\nnotify(first: 1, subject:");
    assert_eq!(
        plugin.semantic_tokens(&doc),
        [
            token(TokenKind::Macro, 1, 7, 6),
            token(TokenKind::Macro, 1, 17, 8),
        ]
    );

    doc.version += 1;
    doc.text = "<?php\n\nnotify(message /* typing */ : );".into();
    assert_eq!(
        plugin.semantic_tokens(&doc),
        [
            token(TokenKind::Function, 2, 0, 6),
            token(TokenKind::Macro, 2, 7, 7),
        ]
    );
}

#[test]
fn phpstorm_styles_for_functions_types_and_constants() {
    let source = r"<?php
use function App\Lib\run as go;
use App\{Thing, function run as go, const NAME};
/** @param array<string, mixed> $payload */
$x = (int) Foo::VALUE;
enum CaseId { case Ready; }
class Config { const FLAG = Foo::class; }
    \count($x); isset($x); $this->check(); namespace\other();
";
    assert_eq!(
        PhpHighlighting::default().semantic_tokens(&document(source)),
        [
            token(TokenKind::Function, 1, 21, 3),
            token(TokenKind::Function, 1, 28, 2),
            token(TokenKind::Function, 2, 25, 3),
            token(TokenKind::Function, 2, 32, 2),
            // The PHPDoc line retains its comment syntax.
            keyword(4, 6, 3),
            token(TokenKind::EnumMember, 4, 16, 5),
            token(TokenKind::EnumMember, 5, 19, 5),
            token(TokenKind::EnumMember, 6, 21, 4),
            keyword(6, 33, 5),
            token(TokenKind::Function, 7, 5, 5),
            keyword(7, 16, 5),
            token(TokenKind::Parameter, 7, 27, 5),
            token(TokenKind::Function, 7, 53, 5),
        ]
    );
}
