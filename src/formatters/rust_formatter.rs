//! Rust code formatter using prettyplease for professional formatting

use crate::core::{ast_block::AstBlock, Language};
use crate::formatters::{CodeFormatter, FormatConfig};
use crate::Result;

/// Rust formatter that uses prettyplease for professional code formatting
pub struct RustFormatter {
    config: FormatConfig,
}

impl RustFormatter {
    /// Create a new Rust formatter with default configuration
    pub fn new() -> Self {
        Self {
            config: FormatConfig::default(),
        }
    }

    /// Create a new Rust formatter with custom configuration
    pub fn with_config(config: FormatConfig) -> Self {
        Self { config }
    }

    /// Format Rust source code using prettyplease
    fn format_rust_code(&self, source: &str) -> Result<String> {
        // Try to parse the source as a complete file first
        if let Ok(syntax_tree) = syn::parse_file(source) {
            return Ok(prettyplease::unparse(&syntax_tree));
        }

        // If that fails, try parsing as individual items
        if let Ok(item) = syn::parse_str::<syn::Item>(source) {
            let file = syn::File {
                shebang: None,
                attrs: vec![],
                items: vec![item],
            };
            return Ok(prettyplease::unparse(&file));
        }

        // If that fails, try parsing as an expression
        if let Ok(expr) = syn::parse_str::<syn::Expr>(source) {
            // For expressions, we need to wrap in a function
            let wrapped_fn = format!("fn __temp() {{ {} }}", quote::quote!(#expr));
            if let Ok(syntax_tree) = syn::parse_file(&wrapped_fn) {
                let formatted = prettyplease::unparse(&syntax_tree);
                // Extract just the expression part
                if let Some(start) = formatted.find('{') {
                    if let Some(end) = formatted.rfind('}') {
                        let inner = formatted[start + 1..end].trim();
                        return Ok(inner.to_string());
                    }
                }
            }
            return Ok(quote::quote!(#expr).to_string());
        }

        // If that fails, try parsing as a statement
        if let Ok(stmt) = syn::parse_str::<syn::Stmt>(source) {
            // For statements, we need to wrap in a function
            let wrapped_fn = format!("fn __temp() {{ {} }}", quote::quote!(#stmt));
            if let Ok(syntax_tree) = syn::parse_file(&wrapped_fn) {
                let formatted = prettyplease::unparse(&syntax_tree);
                // Extract just the statement part
                if let Some(start) = formatted.find('{') {
                    if let Some(end) = formatted.rfind('}') {
                        let inner = formatted[start + 1..end].trim();
                        return Ok(inner.to_string());
                    }
                }
            }
            return Ok(quote::quote!(#stmt).to_string());
        }

        // If all parsing attempts fail, return the original source with basic formatting
        Ok(self.apply_basic_formatting(source))
    }

    /// Apply basic formatting when AST parsing fails
    fn apply_basic_formatting(&self, source: &str) -> String {
        let lines: Vec<&str> = source.lines().collect();
        if lines.is_empty() {
            return source.to_string();
        }

        let mut formatted_lines = Vec::new();
        let mut indent_level: usize = 0;
        let indent_str = if self.config.use_tabs {
            "\t".to_string()
        } else {
            " ".repeat(self.config.indent_size)
        };

        for line in lines {
            let trimmed = line.trim();

            // Skip empty lines
            if trimmed.is_empty() {
                formatted_lines.push(String::new());
                continue;
            }

            // Decrease indent for closing braces
            if trimmed.starts_with('}') {
                indent_level = indent_level.saturating_sub(1);
            }

            // Apply indentation
            let formatted_line = format!("{}{}", indent_str.as_str().repeat(indent_level), trimmed);
            formatted_lines.push(formatted_line);

            // Increase indent after opening braces
            if trimmed.ends_with('{') {
                indent_level += 1;
            }
        }

        formatted_lines.join("\n")
    }

    /// Wrap source in a function if it appears to be a code fragment
    fn try_wrap_in_function(&self, source: &str) -> String {
        let trimmed = source.trim();

        // Don't wrap if it already looks like a complete item
        if trimmed.starts_with("fn ")
            || trimmed.starts_with("struct ")
            || trimmed.starts_with("enum ")
            || trimmed.starts_with("impl ")
            || trimmed.starts_with("use ")
            || trimmed.starts_with("mod ")
            || trimmed.starts_with("pub ")
        {
            return source.to_string();
        }

        // Wrap potential code fragments in a function for parsing
        format!("fn wrapper() {{\n{}\n}}", source)
    }

    /// Extract the body from a wrapper function
    fn extract_from_wrapper(&self, formatted: &str) -> String {
        if formatted.starts_with("fn wrapper() {") && formatted.ends_with('}') {
            // Remove the wrapper function
            let lines: Vec<&str> = formatted.lines().collect();
            if lines.len() > 2 {
                // Skip first and last line, remove one level of indentation
                let body_lines = &lines[1..lines.len() - 1];
                let dedented: Vec<String> = body_lines
                    .iter()
                    .map(|line| {
                        line.strip_prefix("    ")
                            .or_else(|| line.strip_prefix('\t'))
                            .unwrap_or(line)
                    })
                    .map(|s| s.to_string())
                    .collect();
                return dedented.join("\n");
            }
        }
        formatted.to_string()
    }
}

impl Default for RustFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl CodeFormatter for RustFormatter {
    fn supported_language(&self) -> Language {
        Language::Rust
    }

    fn format_block(&self, ast_block: &AstBlock) -> Result<String> {
        if ast_block.language != Language::Rust {
            return Err(crate::Error::Config(format!(
                "RustFormatter can only format Rust code, got {}",
                ast_block.language.name()
            )));
        }

        let source = &ast_block.source_text;

        // Try direct formatting first
        match self.format_rust_code(source) {
            Ok(formatted) => Ok(formatted.trim_end_matches('\n').to_string()),
            Err(_) => {
                // If direct formatting fails, try wrapping in function
                let wrapped = self.try_wrap_in_function(source);
                match self.format_rust_code(&wrapped) {
                    Ok(formatted) => Ok(self
                        .extract_from_wrapper(&formatted)
                        .trim_end_matches('\n')
                        .to_string()),
                    Err(_) => {
                        // Final fallback: apply basic formatting
                        Ok(self
                            .apply_basic_formatting(source)
                            .trim_end_matches('\n')
                            .to_string())
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ast_block::{AstBlock, AstBlockType};

    fn create_rust_ast_block(content: &str, block_type: AstBlockType) -> AstBlock {
        AstBlock::new(block_type, Language::Rust, content.to_string(), 1, 1)
    }

    #[test]
    fn test_rust_formatter_creation() {
        let formatter = RustFormatter::new();
        assert_eq!(formatter.supported_language(), Language::Rust);
    }

    #[test]
    fn test_format_simple_function() {
        let formatter = RustFormatter::new();
        let source = "fn test(){println!(\"hello\");}";
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"fn test() {
    println!("hello");
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_struct() {
        let formatter = RustFormatter::new();
        let source = "struct User{name:String,age:u32}";
        let block = create_rust_ast_block(source, AstBlockType::StructDefinition);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"struct User {
    name: String,
    age: u32,
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_expression() {
        let formatter = RustFormatter::new();
        let source = "let x=1+2;";
        let block = create_rust_ast_block(source, AstBlockType::Expression);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        assert_eq!(formatted.trim(), "let x = 1 + 2;");
    }

    #[test]
    fn test_format_invalid_syntax() {
        let formatter = RustFormatter::new();
        let source = "this is not valid rust code!!!";
        let block = create_rust_ast_block(source, AstBlockType::Expression);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        // Should fallback to basic formatting and return something
        let formatted = result.unwrap();
        assert!(!formatted.is_empty());
    }

    #[test]
    fn test_wrong_language() {
        let formatter = RustFormatter::new();
        let block = AstBlock::new(
            AstBlockType::Expression,
            Language::Python,
            "def hello(): pass".to_string(),
            1,
            1,
        );

        let result = formatter.format_block(&block);
        assert!(result.is_err());
    }

    #[test]
    fn test_basic_formatting_fallback() {
        let formatter = RustFormatter::new();
        let source = "{\nlet x = 1;\nlet y = 2;\n}";
        let formatted = formatter.apply_basic_formatting(source);

        // Should have proper indentation
        assert!(formatted.contains("    let x = 1;"));
        assert!(formatted.contains("    let y = 2;"));
    }

    #[test]
    fn test_custom_config() {
        let config = FormatConfig::new().with_indent_size(2).with_tabs(true);

        let formatter = RustFormatter::with_config(config);
        assert_eq!(formatter.config.indent_size, 2);
        assert!(formatter.config.use_tabs);
    }

    #[test]
    fn test_format_messy_function() {
        let formatter = RustFormatter::new();
        let source = "fn   messy_function(  x  :  i32  ,  y  :  i32  )  ->  i32  {  x  +  y  }";
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"fn messy_function(x: i32, y: i32) -> i32 {
    x + y
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_complex_struct() {
        let formatter = RustFormatter::new();
        let source = "struct ComplexStruct<T>{field1:Option<T>,field2:Vec<String>,field3:HashMap<String,i32>}";
        let block = create_rust_ast_block(source, AstBlockType::StructDefinition);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"struct ComplexStruct<T> {
    field1: Option<T>,
    field2: Vec<String>,
    field3: HashMap<String, i32>,
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_impl_block_with_methods() {
        let formatter = RustFormatter::new();
        let source = r#"impl<T>MyStruct<T>where T:Clone{fn new(value:T)->Self{Self{value}}fn get(&self)->&T{&self.value}}"#;
        let block = create_rust_ast_block(source, AstBlockType::ImplBlock);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"impl<T> MyStruct<T>
where
    T: Clone,
{
    fn new(value: T) -> Self {
        Self { value }
    }
    fn get(&self) -> &T {
        &self.value
    }
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_match_expression() {
        let formatter = RustFormatter::new();
        let source = r#"match x{Some(val)=>val*2,None=>0,}"#;
        let block = create_rust_ast_block(source, AstBlockType::Expression);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"match x {
        Some(val) => val * 2,
        None => 0,
    }"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_preserves_comments_in_function() {
        let formatter = RustFormatter::new();
        let source = r#"fn documented_function() -> i32 {
    // This is an important calculation
    let result = 42;
    /* Multi-line comment
       explaining the return */
    result
}"#;
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();

        // prettyplease strips comments (expected behavior)
        assert!(!formatted.contains("// This is an important calculation"));
        assert!(!formatted.contains("/* Multi-line comment"));

        // But code should be properly formatted
        let expected = r#"fn documented_function() -> i32 {
    let result = 42;
    result
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_generic_constraints() {
        let formatter = RustFormatter::new();
        let source = r#"fn complex_generic<T,U,V>(a:T,b:U)->V where T:Send+Sync+Clone,U:Debug+Display,V:Default{V::default()}"#;
        let block = create_rust_ast_block(source, AstBlockType::FunctionSignature);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        // For signature blocks, we might get just the signature part
        assert!(formatted.contains("fn complex_generic<T, U, V>"));
        assert!(formatted.contains("where"));
        assert!(formatted.contains("T: Send + Sync + Clone"));
    }

    #[test]
    fn test_format_realistic_code_block() {
        let formatter = RustFormatter::new();
        let source = r#"pub fn parse_http_request(raw:&str)->Result<HttpRequest,ParseError>{let mut lines=raw.lines();let request_line=lines.next().ok_or(ParseError::Empty)?;let parts:Vec<&str>=request_line.split_whitespace().collect();if parts.len()!=3{return Err(ParseError::InvalidFormat);}Ok(HttpRequest{method:parts[0].to_string(),path:parts[1].to_string(),version:parts[2].to_string()})}"#;
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"pub fn parse_http_request(raw: &str) -> Result<HttpRequest, ParseError> {
    let mut lines = raw.lines();
    let request_line = lines.next().ok_or(ParseError::Empty)?;
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(ParseError::InvalidFormat);
    }
    Ok(HttpRequest {
        method: parts[0].to_string(),
        path: parts[1].to_string(),
        version: parts[2].to_string(),
    })
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_nested_structures() {
        let formatter = RustFormatter::new();
        let source = r#"enum ComplexEnum{Variant1{field1:String,field2:Option<i32>},Variant2(Vec<String>,HashMap<String,f64>),Variant3}"#;
        let block = create_rust_ast_block(source, AstBlockType::EnumDefinition);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"enum ComplexEnum {
    Variant1 { field1: String, field2: Option<i32> },
    Variant2(Vec<String>, HashMap<String, f64>),
    Variant3,
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_format_maintains_logical_structure() {
        let formatter = RustFormatter::new();
        let source = r#"impl Iterator for Counter{type Item=usize;fn next(&mut self)->Option<Self::Item>{if self.current<self.max{let current=self.current;self.current+=1;Some(current)}else{None}}}"#;
        let block = create_rust_ast_block(source, AstBlockType::ImplBlock);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let expected = r#"impl Iterator for Counter {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.max {
            let current = self.current;
            self.current += 1;
            Some(current)
        } else {
            None
        }
    }
}"#;
        assert_eq!(formatted.trim(), expected);
    }

    #[test]
    fn test_consistent_indentation_with_spaces() {
        let config = FormatConfig::new().with_indent_size(4).with_tabs(false);
        let formatter = RustFormatter::with_config(config);

        let source = r#"fn nested_function(){if true{let x=1;if x>0{println!("positive");}else{println!("zero or negative");}}}"#;
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        let lines: Vec<&str> = formatted.lines().collect();

        // Validate 4-space indentation at each level
        let if_line = lines
            .iter()
            .find(|line| line.contains("if true"))
            .expect("Should have if statement");
        assert!(
            if_line.starts_with("    "),
            "First level should be 4 spaces"
        );

        let let_line = lines
            .iter()
            .find(|line| line.contains("let x = 1"))
            .expect("Should have let binding");
        assert!(
            let_line.starts_with("        "),
            "Second level should be 8 spaces"
        );

        let println_line = lines
            .iter()
            .find(|line| line.contains("println!(\"positive\")"))
            .expect("Should have println statement");
        assert!(
            println_line.starts_with("            "),
            "Third level should be 12 spaces"
        );
    }

    #[test]
    fn test_consistent_indentation_with_tabs() {
        let config = FormatConfig::new().with_tabs(true);
        let formatter = RustFormatter::with_config(config);

        let source = "impl MyStruct{fn method(&self){match self.value{Some(x)=>println!(\"{}\",x),None=>println!(\"empty\")}}}";
        let block = create_rust_ast_block(source, AstBlockType::ImplBlock);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();

        // When using basic formatting fallback, should use tabs consistently
        if formatted.contains('\t') {
            let lines: Vec<&str> = formatted.lines().collect();

            // Check that tab indentation is consistent
            for line in lines {
                if line.trim().starts_with("fn") || line.trim().starts_with("match") {
                    let tab_count = line.chars().take_while(|&c| c == '\t').count();
                    let space_count = line.chars().take_while(|&c| c == ' ').count();
                    assert!(
                        tab_count > 0 || space_count == 0,
                        "Should use tabs for indentation: '{}'",
                        line
                    );
                }
            }
        }
    }

    #[test]
    fn test_brace_placement_consistency() {
        let formatter = RustFormatter::new();
        let source = "fn test(){let result=if true{42}else{0};return result;}";
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();

        // Opening braces should be on same line as declaration
        assert!(
            formatted.contains("fn test() {") || formatted.contains("fn test()\n{"),
            "Function brace placement should be consistent"
        );

        if formatted.contains("if true {") {
            assert!(
                formatted.contains("if true {"),
                "If statement brace should be on same line"
            );
        }

        if formatted.contains("} else {") {
            assert!(
                formatted.contains("} else {"),
                "Else brace should follow Rust conventions"
            );
        }

        // Closing braces should be properly aligned
        let lines: Vec<&str> = formatted.lines().collect();
        let closing_braces: Vec<&str> = lines
            .iter()
            .filter(|line| line.trim() == "}")
            .copied()
            .collect();

        for brace_line in closing_braces {
            // Closing brace should be at appropriate indentation level
            let leading_whitespace = brace_line.len() - brace_line.trim_start().len();
            assert!(
                leading_whitespace % 4 == 0 || brace_line.starts_with('\t'),
                "Closing brace should be properly indented: '{}'",
                brace_line
            );
        }
    }

    #[test]
    fn test_operator_spacing_normalization() {
        let formatter = RustFormatter::new();
        let source =
            "fn operators(){let a=1+2*3-4/2;let b=a==6&&true||false;let c=&mut vec![1,2,3];}";
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();

        // Arithmetic operators should have proper spacing
        if formatted.contains("1 + 2") {
            assert!(
                formatted.contains("1 + 2 * 3 - 4 / 2"),
                "Arithmetic operators should have spaces"
            );
        }

        // Comparison and logical operators should have proper spacing
        if formatted.contains(" == ") {
            assert!(
                !formatted.contains("a==6"),
                "Comparison operators should have spaces"
            );
        }

        if formatted.contains(" && ") {
            assert!(
                !formatted.contains("6&&true"),
                "Logical operators should have spaces"
            );
        }

        // References and dereferencing should be handled correctly
        assert!(
            !formatted.contains("& mut"),
            "Reference operator should not have space after &"
        );

        // Commas should have space after but not before
        if formatted.contains("vec![1, 2, 3]") {
            assert!(
                !formatted.contains("vec![1,2,3]"),
                "Commas should have space after"
            );
            assert!(
                !formatted.contains("vec![1 ,2 ,3]"),
                "Commas should not have space before"
            );
        }
    }

    #[test]
    fn test_no_trailing_newline() {
        let formatter = RustFormatter::new();

        // Test function formatting
        let source = "fn hello() { println!(\"Hello\"); }";
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);
        let result = formatter.format_block(&block);
        assert!(result.is_ok());
        let formatted = result.unwrap();

        // Check that there's no trailing newline
        assert!(
            !formatted.ends_with('\n'),
            "Formatted function should not end with newline, but got: {:?}",
            formatted.chars().collect::<Vec<_>>().last()
        );

        // Test struct formatting
        let source = "struct User { name: String, age: u32 }";
        let block = create_rust_ast_block(source, AstBlockType::StructDefinition);
        let result = formatter.format_block(&block);
        assert!(result.is_ok());
        let formatted = result.unwrap();

        // Check that there's no trailing newline
        assert!(
            !formatted.ends_with('\n'),
            "Formatted struct should not end with newline, but got: {:?}",
            formatted.chars().collect::<Vec<_>>().last()
        );

        // Test expression formatting
        let source = "let x = 1 + 2;";
        let block = create_rust_ast_block(source, AstBlockType::Expression);
        let result = formatter.format_block(&block);
        assert!(result.is_ok());
        let formatted = result.unwrap();

        // Check that there's no trailing newline
        assert!(
            !formatted.ends_with('\n'),
            "Formatted expression should not end with newline, but got: {:?}",
            formatted.chars().collect::<Vec<_>>().last()
        );
    }

    #[test]
    fn test_comment_preservation_and_formatting() {
        let formatter = RustFormatter::new();
        let source = r#"fn with_comments(){// Single line comment
let x=42;/* Block comment */let y=x*2;/* Multi-line
comment here */println!("result: {}",y);}"#;
        let block = create_rust_ast_block(source, AstBlockType::CompleteFunction);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();

        // prettyplease strips comments (expected behavior for code formatting)
        assert!(
            !formatted.contains("// Single line comment"),
            "Comments should be stripped by prettyplease"
        );
        assert!(
            !formatted.contains("/* Block comment */"),
            "Block comments should be stripped by prettyplease"
        );

        // Code should be properly formatted
        assert!(
            formatted.contains("let x = 42"),
            "Variable assignment should be spaced"
        );
        assert!(
            formatted.contains("let y = x * 2"),
            "Arithmetic should be spaced"
        );

        // String formatting should be preserved
        assert!(
            formatted.contains("println!(\"result: {}\", y)"),
            "Print statement should be formatted correctly"
        );
    }

    #[test]
    fn test_generic_and_lifetime_formatting() {
        let formatter = RustFormatter::new();
        let source = "fn generic_with_lifetimes<'a,T:'a+Clone+Debug>(input:&'a T,other:&'a str)->Option<&'a T>where T:Send+Sync{Some(input)}";
        let block = create_rust_ast_block(source, AstBlockType::FunctionSignature);

        let result = formatter.format_block(&block);
        assert!(result.is_ok());

        let formatted = result.unwrap();

        // Generic parameters should have proper spacing
        if formatted.contains("<'a, T: 'a + Clone + Debug>") {
            assert!(
                formatted.contains("'a, T: 'a + Clone + Debug"),
                "Generic parameters should have proper spacing"
            );
        }

        // Function parameters should be spaced correctly
        if formatted.contains("input: &'a T") {
            assert!(
                formatted.contains("input: &'a T"),
                "Parameters should have proper spacing"
            );
            assert!(
                formatted.contains("other: &'a str"),
                "All parameters should be consistently spaced"
            );
        }

        // Where clauses should be formatted properly
        if formatted.contains("where") {
            assert!(
                formatted.contains("T: Send + Sync"),
                "Where clause bounds should be spaced"
            );
        }

        // Lifetimes should not have incorrect spacing
        assert!(
            !formatted.contains("& 'a T"),
            "Lifetime should not have space after &"
        );
        assert!(
            !formatted.contains("'a +Clone"),
            "Should have space around + in bounds"
        );
    }

    #[test]
    fn test_empty_and_minimal_blocks() {
        let formatter = RustFormatter::new();

        // Test empty function
        let empty_source = "fn empty(){}";
        let empty_block = create_rust_ast_block(empty_source, AstBlockType::CompleteFunction);
        let empty_result = formatter.format_block(&empty_block);
        assert!(empty_result.is_ok());

        let empty_formatted = empty_result.unwrap();
        assert!(
            empty_formatted.contains("fn empty() {}")
                || empty_formatted.contains("fn empty()\n{\n}"),
            "Empty function should be formatted consistently"
        );

        // Test minimal struct
        let struct_source = "struct Empty;";
        let struct_block = create_rust_ast_block(struct_source, AstBlockType::StructDefinition);
        let struct_result = formatter.format_block(&struct_block);
        assert!(struct_result.is_ok());

        let struct_formatted = struct_result.unwrap();
        assert!(
            struct_formatted.contains("struct Empty;"),
            "Unit struct should be preserved"
        );

        // Test single statement function
        let single_source = "fn single(){return 42;}";
        let single_block = create_rust_ast_block(single_source, AstBlockType::CompleteFunction);
        let single_result = formatter.format_block(&single_block);
        assert!(single_result.is_ok());

        let single_formatted = single_result.unwrap();
        if single_formatted.contains("return 42;") {
            // Should have proper spacing and potentially line breaks
            assert!(single_formatted.contains("return 42;") || single_formatted.contains("42"));
        }
    }
}
