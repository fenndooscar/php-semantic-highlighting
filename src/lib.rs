use openidea_plugin::semantic_tokens::{
    Document, SemanticToken, SemanticTokens, TokenKind, TokenModifier,
};
use openidea_plugin::views::{View, ViewEvent, Viewport, Views};
use openidea_plugin::{Error, Invocation, Plugin, Position, Range, host, register_plugin, text};
use std::ops::Range as ByteRange;
use tree_sitter::{Node, Parser};

const COLORS_DIALOG: &str = "php-colors";
const BASE_THEME: &str = include_str!("../themes/phpstorm-php-dark.theme.json");

struct PhpHighlighting {
    parser: Parser,
}

impl Default for PhpHighlighting {
    fn default() -> Self {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_php::LANGUAGE_PHP.into())
            .expect("bundled PHP grammar must match the Tree-sitter version");
        Self { parser }
    }
}

impl Plugin for PhpHighlighting {
    fn run_command(
        &mut self,
        id: &str,
        _: &Invocation,
        _: Option<&str>,
    ) -> Result<Option<String>, Error> {
        if id != "customize-colors" {
            return Err(Error::NotFound(id.into()));
        }
        host::reveal_view(COLORS_DIALOG)?;
        Ok(None)
    }
}

impl Views for PhpHighlighting {
    fn render(&mut self, view: &str, _: Option<Viewport>, _: &Invocation) -> Result<View, Error> {
        Err(Error::NotFound(view.into()))
    }

    fn handle(&mut self, view: &str, event: ViewEvent, _: &Invocation) -> Result<(), Error> {
        if view == COLORS_DIALOG
            && matches!(event, ViewEvent::Message(request) if request == "get-theme")
        {
            host::post_view_message(COLORS_DIALOG, BASE_THEME)?;
        }
        Ok(())
    }
}

impl SemanticTokens for PhpHighlighting {
    fn semantic_tokens(&mut self, doc: &Document) -> Vec<SemanticToken> {
        let source = doc.text.as_str();
        let Some(tree) = self.parser.parse(source, None) else {
            return Vec::new();
        };
        let mut cursor = tree.walk();
        let mut tokens = Vec::new();
        let mut positions = Positions::default();
        let mut emit = |bytes: ByteRange<usize>, style: Style| {
            // The editor accepts only nonempty ranges on a single line.
            if source
                .get(bytes.clone())
                .is_some_and(|text| !text.is_empty() && !text.contains('\n'))
            {
                let start = positions.advance(source, bytes.start);
                let end = positions.advance(source, bytes.end);
                tokens.push(style.token(Range { start, end }));
            }
        };

        loop {
            let node = cursor.node();
            if let Some(style) = token_style(node, cursor.field_name(), source) {
                let mut bytes = node.byte_range();
                if style == Style::NamedArgument
                    && let Some(colon) = argument_colon(node)
                    && source.as_bytes()[bytes.end..colon.start_byte()]
                        .iter()
                        .all(|&b| matches!(b, b' ' | b'\t'))
                {
                    bytes.end = colon.end_byte();
                }
                emit(bytes, style);
            } else if cursor.goto_first_child() {
                continue;
            }

            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return tokens;
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Attribute,
    Constant,
    FunctionCall,
    Keyword,
    NamedArgument,
    Parameter,
}

impl Style {
    fn token(self, range: Range) -> SemanticToken {
        let kind = match self {
            Self::Attribute => TokenKind::Decorator,
            Self::Constant => TokenKind::EnumMember,
            Self::FunctionCall => TokenKind::Function,
            Self::Keyword => TokenKind::Type,
            // OpenIDEA 0.1.57 has no dedicated named-argument style. Its Macro
            // style reads --syn-annotation, independently of parameters and decorators.
            Self::NamedArgument => TokenKind::Macro,
            Self::Parameter => TokenKind::Parameter,
        };
        let token = SemanticToken::new(range, kind);
        if self == Self::Keyword {
            token.modifier(TokenModifier::DefaultLibrary)
        } else {
            token
        }
    }
}

fn token_style(node: Node<'_>, field: Option<&str>, source: &str) -> Option<Style> {
    match node.kind() {
        "name" | "qualified_name" | "relative_name" => {
            let parent = node.parent()?;
            match parent.kind() {
                "attribute" => Some(Style::Attribute),
                "argument" if field == Some("name") || missing_argument_value(node, parent) => {
                    Some(Style::NamedArgument)
                }
                // An unfinished call at EOF can put the label and colon directly in ERROR.
                "ERROR" if field == Some("name") && argument_colon(node).is_some() => {
                    Some(Style::NamedArgument)
                }
                "class_constant_access_expression" if next_code_sibling(node).is_none() => {
                    if source.as_bytes()[node.byte_range()].eq_ignore_ascii_case(b"class") {
                        Some(Style::Keyword)
                    } else {
                        Some(Style::Constant)
                    }
                }
                "const_element" if next_code_sibling(node).is_some_and(|n| n.kind() == "=") => {
                    Some(Style::Constant)
                }
                "enum_case" if field == Some("name") => Some(Style::Constant),
                "function_call_expression"
                    if field == Some("function") && node.kind() == "name" =>
                {
                    if ["isset", "empty", "eval"].iter().any(|keyword| {
                        source.as_bytes()[node.byte_range()]
                            .eq_ignore_ascii_case(keyword.as_bytes())
                    }) {
                        Some(Style::Keyword)
                    } else {
                        Some(Style::FunctionCall)
                    }
                }
                _ if node.kind() == "name" && is_qualified_function_call(node, parent) => {
                    Some(Style::FunctionCall)
                }
                _ if node.kind() == "name" && is_imported_function(node, parent) => {
                    Some(Style::FunctionCall)
                }
                _ => None,
            }
        }
        "#[" | "]" if node.parent().is_some_and(|n| n.kind() == "attribute_group") => {
            Some(Style::Attribute)
        }
        "primitive_type" | "bottom_type" | "cast_type" | "readonly_modifier" | "instanceof" => {
            Some(Style::Keyword)
        }
        "variable_name"
            if &source.as_bytes()[node.byte_range()] == b"$this"
                || is_promoted_property(node, source) =>
        {
            Some(Style::Parameter)
        }
        _ => None,
    }
}

fn is_qualified_function_call(name: Node<'_>, qualified: Node<'_>) -> bool {
    matches!(qualified.kind(), "qualified_name" | "relative_name")
        && next_code_sibling(name).is_none()
        && qualified.parent().is_some_and(|call| {
            call.kind() == "function_call_expression"
                && call.child_by_field_name("function") == Some(qualified)
        })
}

fn is_imported_function(name: Node<'_>, parent: Node<'_>) -> bool {
    let clause = if parent.kind() == "qualified_name" {
        if next_code_sibling(name).is_some() {
            return false;
        }
        parent.parent()
    } else {
        Some(parent)
    };
    let Some(clause) = clause.filter(|n| n.kind() == "namespace_use_clause") else {
        return false;
    };
    // In a group, `use function App\{a, b}` declares the type on the whole statement.
    let import_type = clause.child_by_field_name("type").or_else(|| {
        clause
            .parent()
            .filter(|n| n.kind() == "namespace_use_group")?
            .parent()?
            .child_by_field_name("type")
    });
    import_type.is_some_and(|n| n.kind() == "function")
}

fn next_code_sibling(node: Node<'_>) -> Option<Node<'_>> {
    let mut next = node.next_sibling()?;
    while next.kind() == "comment" {
        next = next.next_sibling()?;
    }
    Some(next)
}

fn argument_colon(name: Node<'_>) -> Option<Node<'_>> {
    if let Some(colon) = next_code_sibling(name).filter(|n| n.kind() == ":") {
        return Some(colon);
    }
    let argument = name.parent()?;
    if argument.kind() == "argument" && missing_argument_value(name, argument) {
        return next_code_sibling(argument)?.child(0);
    }
    None
}

fn missing_argument_value(name: Node<'_>, argument: Node<'_>) -> bool {
    // With a closing parenthesis already present, `f(label: )` can parse as an
    // argument consisting of the bare label followed by an ERROR containing the colon.
    name.kind() == "name"
        && name.byte_range() == argument.byte_range()
        && next_code_sibling(argument).is_some_and(|next| {
            next.is_error()
                && next.child_count() == 1
                && next.child(0).is_some_and(|n| n.kind() == ":")
        })
}

fn is_promoted_property(variable: Node<'_>, source: &str) -> bool {
    let Some(parent) = variable.parent() else {
        return false;
    };
    let binding = if parent.kind() == "by_ref" {
        parent
    } else {
        variable
    };
    let Some(promotion) = binding.parent() else {
        return false;
    };
    promotion.kind() == "property_promotion_parameter"
        && promotion.child_by_field_name("name") == Some(binding)
        && promotion
            .parent()
            .and_then(|params| params.parent())
            .is_some_and(|method| {
                method.kind() == "method_declaration"
                    && method.child_by_field_name("name").is_some_and(|name| {
                        source.as_bytes()[name.byte_range()].eq_ignore_ascii_case(b"__construct")
                    })
            })
}

#[derive(Default)]
struct Positions {
    byte: usize,
    position: Position,
}

impl Positions {
    fn advance(&mut self, source: &str, end: usize) -> Position {
        // The cursor visits tokens in source order. Convert only the text since
        // the previous endpoint so the SDK helper does not rescan the document.
        let segment = &source[self.byte..end];
        let delta = text::position(segment, segment.len());
        self.position.line += delta.line;
        self.position.character = if delta.line == 0 {
            self.position.character + delta.character
        } else {
            delta.character
        };
        self.byte = end;
        self.position
    }
}

register_plugin!(PhpHighlighting, semantic_tokens, views);

#[cfg(test)]
mod tests;
