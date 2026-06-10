use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse::Parser, parse_macro_input, punctuated::Punctuated, ItemStruct, LitInt, Token,
};

#[proc_macro_attribute]
pub fn bounded(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = Punctuated::<LitInt, Token![,]>::parse_terminated
        .parse(attr)
        .expect("#[bounded] expects two integer literals: #[bounded(min, max)]");
    assert!(args.len() == 2, "#[bounded] expects exactly two arguments");
    let min = &args[0];
    let max = &args[1];

    let input = parse_macro_input!(item as ItemStruct);

    eprintln!("\n=== #[bounded({min}, {max})] on struct `{}` ===", input.ident);
    eprintln!("{:#?}", input);

    let name = &input.ident;
    let vis = &input.vis;
    let fields = &input.fields;

    let field_ty = match fields.iter().next() {
        Some(f) => &f.ty,
        None => panic!("#[bounded] requires a struct with at least one field"),
    };

    quote! {
        // Derive Copy + Clone so arithmetic ops consume by value without moves.
        #[derive(Debug, Copy, Clone)]
        #vis struct #name #fields

        impl #name {
            /// Compile-time constructor: bounds are checked inside a `const {}` block,
            /// so an out-of-range literal is rejected by the compiler (E0080), never
            /// by a runtime panic.
            pub const fn new<const VAL: #field_ty>() -> Self {
                const {
                    assert!(
                        VAL >= #min && VAL <= #max,
                        "value is outside the declared compile-time bounds"
                    )
                };
                Self { value: VAL }
            }
        }

        impl std::ops::Add for #name {
            /// Returns `Err` instead of panicking when the result would exceed the
            /// declared maximum, forcing the caller to handle the edge case.
            type Output = Result<Self, String>;

            fn add(self, rhs: Self) -> Self::Output {
                // `checked_add` eliminates the implicit overflow panic that PanicKiller
                // classifies as an "arithmetic overflow check" (Table 2 of the paper).
                match self.value.checked_add(rhs.value) {
                    Some(v) if v <= #max => Ok(Self { value: v }),
                    Some(v) => Err(format!(
                        "addition result {} exceeds maximum bound {}",
                        v, #max
                    )),
                    None => Err(String::from(
                        "addition overflowed the underlying integer type",
                    )),
                }
            }
        }

        impl std::ops::Sub for #name {
            /// Returns `Err` instead of panicking when the result would fall below the
            /// declared minimum.
            type Output = Result<Self, String>;

            fn sub(self, rhs: Self) -> Self::Output {
                // `checked_sub` handles underflow for unsigned types without panicking.
                match self.value.checked_sub(rhs.value) {
                    Some(v) if v >= #min => Ok(Self { value: v }),
                    Some(v) => Err(format!(
                        "subtraction result {} is below minimum bound {}",
                        v, #min
                    )),
                    None => Err(String::from(
                        "subtraction underflowed the underlying integer type",
                    )),
                }
            }
        }
    }
    .into()
}
