use syn::{
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    Ident, Token, Type, Visibility, LitStr,
};


pub struct ErrorEntry {
    pub kind: Ident,
    pub error_type: Option<Type>,
    pub display: LitStr,
    pub message: Option<LitStr>,
    pub default: bool,
} impl Parse for ErrorEntry {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let kind: Ident = input.parse()?;

        let error_type = if input.peek(syn::token::Paren) {
            let content;
            syn::parenthesized!(content in input);
            Some(content.parse()?)
        } else {
            None
        };

        input.parse::<Token![=>]>()?;
        let display: LitStr = input.parse()?;

        let message = if input.peek(Token![:]) {
            input.parse::<Token![:]>()?;
            Some(input.parse()?)
        } else {
            None
        };

        let default = if input.peek(syn::token::Bracket) {
            let content;
            syn::bracketed!(content in input);
            let flag: Ident = content.parse()?;

            if flag != "default" {
                return Err(syn::Error::new(
                    flag.span(),
                    "Expected `default`",
                ));
            }

            true
        } else {
            false
        };

        Ok(Self {
            kind,
            error_type,
            display,
            message,
            default,
        })
    }
}

pub struct ErrorDefinition {
    pub visibility: Visibility,
    pub name: Ident,
    pub entries: Punctuated<ErrorEntry, Token![,]>,
    pub result: Ident
} impl Parse for ErrorDefinition {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let visibility: Visibility = input.parse()?;
        let name: Ident = input.parse()?;

        let content;
        syn::braced!(content in input);

        let entries = content.parse_terminated(
            ErrorEntry::parse,
            Token![,],
        )?;

        input.parse::<Token![->]>()?;

        let result: Ident = input.parse()?;

        Ok(Self {
            visibility,
            name,
            entries,
            result
        })
    }
}