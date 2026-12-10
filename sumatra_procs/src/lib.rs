use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{Ident, LitStr, Token, Visibility, parse::Parse, parse_macro_input};

struct JavaConst {
    vis: Option<Visibility>,
    package: LitStr,
}

impl Parse for JavaConst {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let package = input.parse::<LitStr>()?;
        let vis = input
            .parse::<Token![as]>()
            .ok()
            .and_then(|_| input.parse::<Visibility>().ok());
        Ok(JavaConst { package, vis })
    }
}

#[proc_macro]
pub fn java_path(tokens: TokenStream) -> TokenStream {
    let JavaConst { vis, package } = parse_macro_input!(tokens as JavaConst);
    let jpackage = package.value();
    let field_name = Ident::new(&parse_jpackage(&jpackage), Span::call_site());

    quote!(#vis const #field_name: &str = #package;).into()
}

fn parse_jpackage(name: &str) -> String {
    let mut const_name = String::with_capacity(name.len());
    let mut was_lower = false;
    name.chars().for_each(|c| match (c, was_lower) {
        ('/' | '\\' | '.' | '$', _) => {
            const_name.push('_');
            was_lower = false;
        }
        ('A'..='Z', true) => {
            const_name.push('_');
            const_name.push(c.to_ascii_uppercase());
            was_lower = false;
        }
        ('a'..='z', false) => {
            const_name.push(c.to_ascii_uppercase());
            was_lower = true;
        }
        _ => const_name.push(c.to_ascii_uppercase()),
    });
    const_name
}

#[cfg(test)]
mod tests {
    use super::parse_jpackage;
    const JAVA_STRING: &str = "java/lang/String";
    const CAMEL_CASE: &str = "java/lang/StringUTF16";
    const WITH_DOT: &str = "java/lang/Object.Dotted";
    const SUBCLASS: &str = "jdk/internal/util/SystemProps$Raw";

    #[test]
    fn simple_conv() {
        let const_name = parse_jpackage(JAVA_STRING);
        assert_eq!(const_name, "JAVA_LANG_STRING")
    }

    #[test]
    fn conv_camel_case() {
        let const_name = parse_jpackage(CAMEL_CASE);
        assert_eq!(const_name, "JAVA_LANG_STRING_UTF16")
    }

    #[test]
    fn conv_dot() {
        let const_name = parse_jpackage(WITH_DOT);
        assert_eq!(const_name, "JAVA_LANG_OBJECT_DOTTED")
    }

    #[test]
    fn conv_subclass() {
        let const_name = parse_jpackage(SUBCLASS);
        assert_eq!(const_name, "JDK_INTERNAL_UTIL_SYSTEM_PROPS_RAW")
    }
}
