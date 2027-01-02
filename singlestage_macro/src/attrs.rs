use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{FnArg, ItemFn, parse_macro_input, parse_quote};

/// This is hacky but it works
///
/// This macro adds html attributes as props to leptos components while skipping over any already in
/// use and then creates a spread to be used on the wrapped element.
pub fn attrs(attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);

    let ItemFn {
        attrs,
        vis,
        mut sig,
        block,
        ..
    } = input;

    let global: Vec<(&str, FnArg, &str)> = vec![
        (
            "accesskey",
            parse_quote! {#[prop(optional, into)] accesskey: MaybeProp<String>},
            "                    accesskey=move || accesskey.get()\n",
        ),
        (
            "autocapitalize",
            parse_quote! {#[prop(optional, into)] autocapitalize: MaybeProp<String>},
            "                    autocapitalize=move || autocapitalize.get()\n",
        ),
        (
            "autofocus",
            parse_quote! {#[prop(optional, into)] autofocus: MaybeProp<bool>},
            "                    autofocus=move || autofocus.get()\n",
        ),
        (
            "class",
            parse_quote! {#[doc = r"Adds a CSS class to an element."] #[prop(optional, into)] class: MaybeProp<String>},
            "                    class=move || class.get()\n",
        ),
        (
            "contenteditable",
            parse_quote! {#[prop(optional, into)] contenteditable: MaybeProp<String>},
            "                    contenteditable=move || contenteditable.get()\n",
        ),
        (
            "dir",
            parse_quote! {#[prop(optional, into)] dir: MaybeProp<String>},
            "                    dir=move || dir.get()\n",
        ),
        (
            "draggable",
            parse_quote! {#[prop(optional, into)] draggable: MaybeProp<bool>},
            "                    draggable=move || draggable.get()\n",
        ),
        (
            "enterkeyhint",
            parse_quote! {#[prop(optional, into)] enterkeyhint: MaybeProp<String>},
            "                    enterkeyhint=move || enterkeyhint.get()\n",
        ),
        (
            "exportparts",
            parse_quote! {#[prop(optional, into)] exportparts: MaybeProp<String>},
            "                    exportparts=move || exportparts.get()\n",
        ),
        (
            "hidden",
            parse_quote! {#[prop(optional, into)] hidden: MaybeProp<String>},
            "                    hidden=move || hidden.get()\n",
        ),
        (
            "id",
            parse_quote! {#[doc = r"The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document."] #[prop(optional, into)] id: MaybeProp<String>},
            "                    id=move || id.get()\n",
        ),
        (
            "inert",
            parse_quote! {#[prop(optional, into)] inert: MaybeProp<bool>},
            "                    inert=move || inert.get()\n",
        ),
        (
            "inputmode",
            parse_quote! {#[prop(optional, into)] inputmode: MaybeProp<String>},
            "                    inputmode=move || inputmode.get()\n",
        ),
        (
            "is",
            parse_quote! {#[prop(optional, into)] is: MaybeProp<String>},
            "                    is=move || is.get()\n",
        ),
        (
            "itemid",
            parse_quote! {#[prop(optional, into)] itemid: MaybeProp<String>},
            "                    itemid=move || itemid.get()\n",
        ),
        (
            "itemprop",
            parse_quote! {#[prop(optional, into)] itemprop: MaybeProp<String>},
            "                    itemprop=move || itemprop.get()\n",
        ),
        (
            "itemref",
            parse_quote! {#[prop(optional, into)] itemref: MaybeProp<String>},
            "                    itemref=move || itemref.get()\n",
        ),
        (
            "itemscope",
            parse_quote! {#[prop(optional, into)] itemscope: MaybeProp<String>},
            "                    itemscope=move || itemscope.get()\n",
        ),
        (
            "itemtype",
            parse_quote! {#[prop(optional, into)] itemtype: MaybeProp<String>},
            "                    itemtype=move || itemtype.get()\n",
        ),
        (
            "lang",
            parse_quote! {#[prop(optional, into)] lang: MaybeProp<String>},
            "                    lang=move || lang.get()\n",
        ),
        (
            "nonce",
            parse_quote! {#[prop(optional, into)] nonce: MaybeProp<String>},
            "                    nonce=move || nonce.get()\n",
        ),
        (
            "part",
            parse_quote! {#[prop(optional, into)] part: MaybeProp<String>},
            "                    part=move || part.get()\n",
        ),
        (
            "popover",
            parse_quote! {#[prop(optional, into)] popover: MaybeProp<String>},
            "                    popover=move || popover.get()\n",
        ),
        (
            "role",
            parse_quote! {#[prop(optional, into)] role: MaybeProp<String>},
            "                    role=move || role.get()\n",
        ),
        (
            "slot",
            parse_quote! {#[prop(optional, into)] slot: MaybeProp<String>},
            "                    slot=move || slot.get()\n",
        ),
        (
            "spellcheck",
            parse_quote! {#[prop(optional, into)] spellcheck: MaybeProp<String>},
            "                    spellcheck=move || spellcheck.get()\n",
        ),
        (
            "style",
            parse_quote! {#[prop(optional, into)] style: MaybeProp<String>},
            "                    style=move || style.get()\n",
        ),
        (
            "tabindex",
            parse_quote! {#[prop(optional, into)] tabindex: MaybeProp<String>},
            "                    tabindex=move || tabindex.get()\n",
        ),
        (
            "title",
            parse_quote! {#[prop(optional, into)] title: MaybeProp<String>},
            "                    title=move || title.get()\n",
        ),
        (
            "translate",
            parse_quote! {#[prop(optional, into)] translate: MaybeProp<String>},
            "                    translate=move || translate.get()\n",
        ),
    ];

    let td: Vec<(&str, FnArg, &str)> = vec![
        (
            "colspan",
            parse_quote! {#[prop(optional, into)] colspan: MaybeProp<usize>},
            "                    colspan=move || colspan.get()\n",
        ),
        (
            "headers",
            parse_quote! {#[prop(optional, into)] headers: MaybeProp<String>},
            "                    headers=move || headers.get()\n",
        ),
        (
            "rowspan",
            parse_quote! {#[prop(optional, into)] rowspan: MaybeProp<usize>},
            "                    rowspan=move || rowspan.get()\n",
        ),
    ];

    let th: Vec<(&str, FnArg, &str)> = vec![
        (
            "abbr",
            parse_quote! {#[prop(optional, into)] abbr: MaybeProp<String>},
            "                    abbr=move || abbr.get()\n",
        ),
        (
            "colspan",
            parse_quote! {#[prop(optional, into)] colspan: MaybeProp<usize>},
            "                    colspan=move || colspan.get()\n",
        ),
        (
            "headers",
            parse_quote! {#[prop(optional, into)] headers: MaybeProp<String>},
            "                    headers=move || headers.get()\n",
        ),
        (
            "rowspan",
            parse_quote! {#[prop(optional, into)] rowspan: MaybeProp<usize>},
            "                    rowspan=move || rowspan.get()\n",
        ),
        (
            "scope",
            parse_quote! {#[prop(optional, into)] scope: MaybeProp<String>},
            "                    scope=move || scope.get()\n",
        ),
    ];

    let input: Vec<(&str, FnArg, &str)> = vec![
        (
            "accept",
            parse_quote! {#[prop(optional, into)] accept: MaybeProp<String>},
            "                    accept=move || accept.get()\n",
        ),
        (
            "alt",
            parse_quote! {#[prop(optional, into)] alt: MaybeProp<String>},
            "                    alt=move || alt.get()\n",
        ),
        (
            "autocomplete",
            parse_quote! {#[prop(optional, into)] autocomplete: MaybeProp<String>},
            "                    autocomplete=move || autocomplete.get()\n",
        ),
        (
            "capture",
            parse_quote! {#[prop(optional, into)] capture: MaybeProp<String>},
            "                    capture=move || capture.get()\n",
        ),
        (
            "dirname",
            parse_quote! {#[prop(optional, into)] dirname: MaybeProp<String>},
            "                    dirname=move || dirname.get()\n",
        ),
        (
            "disabled",
            parse_quote! {#[prop(optional, into)] disabled: MaybeProp<bool>},
            "                    disabled=move || disabled.get()\n",
        ),
        (
            "form",
            parse_quote! {#[prop(optional, into)] form: MaybeProp<String>},
            "                    form=move || form.get()\n",
        ),
        (
            "formaction",
            parse_quote! {#[prop(optional, into)] formaction: MaybeProp<String>},
            "                    formaction=move || formaction.get()\n",
        ),
        (
            "formenctype",
            parse_quote! {#[prop(optional, into)] formenctype: MaybeProp<String>},
            "                    formenctype=move || formenctype.get()\n",
        ),
        (
            "formmethod",
            parse_quote! {#[prop(optional, into)] formmethod: MaybeProp<String>},
            "                    formmethod=move || formmethod.get()\n",
        ),
        (
            "formnovalidate",
            parse_quote! {#[prop(optional, into)] formnovalidate: MaybeProp<bool>},
            "                    formnovalidate=move || formnovalidate.get()\n",
        ),
        (
            "formtarget",
            parse_quote! {#[prop(optional, into)] formtarget: MaybeProp<String>},
            "                    formtarget=move || formtarget.get()\n",
        ),
        (
            "height",
            parse_quote! {#[prop(optional, into)] height: MaybeProp<usize>},
            "                    height=move || height.get()\n",
        ),
        (
            "list",
            parse_quote! {#[prop(optional, into)] list: MaybeProp<String>},
            "                    list=move || list.get()\n",
        ),
        (
            "max",
            parse_quote! {#[prop(optional, into)] max: MaybeProp<String>},
            "                    max=move || max.get()\n",
        ),
        (
            "maxlength",
            parse_quote! {#[prop(optional, into)] maxlength: MaybeProp<usize>},
            "                    maxlength=move || maxlength.get()\n",
        ),
        (
            "min",
            parse_quote! {#[prop(optional, into)] min: MaybeProp<String>},
            "                    min=move || min.get()\n",
        ),
        (
            "minlength",
            parse_quote! {#[prop(optional, into)] minlength: MaybeProp<usize>},
            "                    minlength=move || minlength.get()\n",
        ),
        (
            "multiple",
            parse_quote! {#[prop(optional, into)] multiple: MaybeProp<bool>},
            "                    multiple=move || multiple.get()\n",
        ),
        (
            "name",
            parse_quote! {#[prop(optional, into)] name: MaybeProp<String>},
            "                    name=move || name.get()\n",
        ),
        (
            "pattern",
            parse_quote! {#[prop(optional, into)] pattern: MaybeProp<String>},
            "                    pattern=move || pattern.get()\n",
        ),
        (
            "placeholder",
            parse_quote! {#[prop(optional, into)] placeholder: MaybeProp<String>},
            "                    placeholder=move || placeholder.get()\n",
        ),
        (
            "readonly",
            parse_quote! {#[prop(optional, into)] readonly: MaybeProp<bool>},
            "                    readonly=move || readonly.get()\n",
        ),
        (
            "size",
            parse_quote! {#[prop(optional, into)] size: MaybeProp<usize>},
            "                    size=move || size.get()\n",
        ),
        (
            "src",
            parse_quote! {#[prop(optional, into)] src: MaybeProp<String>},
            "                    src=move || src.get()\n",
        ),
        (
            "step",
            parse_quote! {#[prop(optional, into)] step: MaybeProp<String>},
            "                    step=move || step.get()\n",
        ),
        (
            "width",
            parse_quote! {#[prop(optional, into)] width: MaybeProp<usize>},
            "                    width=move || width.get()\n",
        ),
    ];

    let details: Vec<(&str, FnArg, &str)> = vec![
        (
            "open",
            parse_quote! {#[prop(optional, into)] open: MaybeProp<bool>},
            "                    open=move || open.get()\n",
        ),
        (
            "name",
            parse_quote! {#[prop(optional, into)] name: MaybeProp<String>},
            "                    name=move || name.get()\n",
        ),
    ];

    let img: Vec<(&str, FnArg, &str)> = vec![
        (
            "alt",
            parse_quote! {#[prop(optional, into)] alt: MaybeProp<String>},
            "                    alt=move || alt.get()\n",
        ),
        (
            "crossorigin",
            parse_quote! {#[prop(optional, into)] crossorigin: MaybeProp<String>},
            "                    crossorigin=move || crossorigin.get()\n",
        ),
        (
            "decoding",
            parse_quote! {#[prop(optional, into)] decoding: MaybeProp<String>},
            "                    decoding=move ||  decoding.get()\n",
        ),
        (
            "elementtiming",
            parse_quote! {#[prop(optional, into)] elementtiming: MaybeProp<String>},
            "                    elementtiming=move ||  elementtiming.get()\n",
        ),
        (
            "fetchpriority",
            parse_quote! {#[prop(optional, into)] fetchpriority: MaybeProp<String>},
            "                    fetchpriority=move ||  fetchpriority.get()\n",
        ),
        (
            "height",
            parse_quote! {#[prop(optional, into)] height: MaybeProp<usize>},
            "                    height=move ||  height.get()\n",
        ),
        (
            "ismap",
            parse_quote! {#[prop(optional, into)] ismap: MaybeProp<bool>},
            "                    ismap=move ||  ismap.get()\n",
        ),
        (
            "loading",
            parse_quote! {#[prop(optional, into)] loading: MaybeProp<String>},
            "                    loading=move ||  loading.get()\n",
        ),
        (
            "referrerpolicy",
            parse_quote! {#[prop(optional, into)] referrerpolicy: MaybeProp<String>},
            "                    referrerpolicy=move ||  referrerpolicy.get()\n",
        ),
        (
            "sizes",
            parse_quote! {#[prop(optional, into)] sizes: MaybeProp<String>},
            "                    sizes=move ||  sizes.get()\n",
        ),
        (
            "src",
            parse_quote! {#[prop(optional, into)] src: MaybeProp<String>},
            "                    src=move ||  src.get()\n",
        ),
        (
            "srcset",
            parse_quote! {#[prop(optional, into)] srcset: MaybeProp<String>},
            "                    srcset=move ||  srcset.get()\n",
        ),
        (
            "usemap",
            parse_quote! {#[prop(optional, into)] usemap: MaybeProp<String>},
            "                    usemap=move ||  usemap.get()\n",
        ),
        (
            "width",
            parse_quote! {#[prop(optional, into)] width: MaybeProp<usize>},
            "                    width=move ||  width.get()\n",
        ),
    ];

    let li: Vec<(&str, FnArg, &str)> = vec![(
        "value",
        parse_quote! {#[prop(optional, into)] value: MaybeProp<String>},
        "                    value=move || value.get()\n",
    )];

    let ol: Vec<(&str, FnArg, &str)> = vec![
        (
            "number_type",
            parse_quote! {#[prop(optional, into)] number_type: MaybeProp<String>},
            "                    type=move || number_type.get()\n",
        ),
        (
            "reversed",
            parse_quote! {#[prop(optional, into)] reversed: MaybeProp<String>},
            "                    reversed=move || reversed.get()\n",
        ),
        (
            "start",
            parse_quote! {#[prop(optional, into)] start: MaybeProp<String>},
            "                    start=move || start.get()\n",
        ),
    ];

    let button: Vec<(&str, FnArg, &str)> = vec![
        (
            "command",
            parse_quote! {#[prop(optional, into)] command: MaybeProp<String>},
            "                    command=move || command.get()\n",
        ),
        (
            "commandfor",
            parse_quote! {#[prop(optional, into)] commandfor: MaybeProp<String>},
            "                    commandfor=move || commandfor.get()\n",
        ),
        (
            "disabled",
            parse_quote! {#[prop(optional, into)] disabled: MaybeProp<String>},
            "                    disabled=move || disabled.get()\n",
        ),
        (
            "form",
            parse_quote! {#[prop(optional, into)] form: MaybeProp<String>},
            "                    form=move || form.get()\n",
        ),
        (
            "formaction",
            parse_quote! {#[prop(optional, into)] formaction: MaybeProp<String>},
            "                    formaction=move || formaction.get()\n",
        ),
        (
            "formenctype",
            parse_quote! {#[prop(optional, into)] formenctype: MaybeProp<String>},
            "                    formenctype=move || formenctype.get()\n",
        ),
        (
            "formmethod",
            parse_quote! {#[prop(optional, into)] formmethod: MaybeProp<String>},
            "                    formmethod=move || formmethod.get()\n",
        ),
        (
            "formnovalidate",
            parse_quote! {#[prop(optional, into)] formnovalidate: MaybeProp<String>},
            "                    formnovalidate=move || formnovalidate.get()\n",
        ),
        (
            "formtarget",
            parse_quote! {#[prop(optional, into)] formtarget: MaybeProp<String>},
            "                    formtarget=move || formtarget.get()\n",
        ),
        (
            "name",
            parse_quote! {#[prop(optional, into)] name: MaybeProp<String>},
            "                    name=move || name.get()\n",
        ),
        (
            "popovertarget",
            parse_quote! {#[prop(optional, into)] popovertarget: MaybeProp<String>},
            "                    popovertarget=move || popovertarget.get()\n",
        ),
        (
            "popovertargetaction",
            parse_quote! {#[prop(optional, into)] popovertargetaction: MaybeProp<String>},
            "                    popovertargetaction=move || popovertargetaction.get()\n",
        ),
        (
            "value",
            parse_quote! {#[prop(optional, into)] value: MaybeProp<String>},
            "                    value=move || value.get()\n",
        ),
    ];

    // TODO: impl for Reactive
    let fieldset: Vec<(&str, FnArg, &str)> = vec![
        (
            "disabled",
            parse_quote! {#[prop(optional, into)] disabled: Reactive<bool>},
            "                    disabled=move || disabled.get()\n",
        ),
        (
            "form",
            parse_quote! {#[prop(optional, into)] form: MaybeProp<String>},
            "                    form=move || form.get()\n",
        ),
        (
            "name",
            parse_quote! {#[prop(optional, into)] name: MaybeProp<String>},
            "                    name=move || name.get()\n",
        ),
    ];

    // TODO: impl for Reactive
    let checkbox: Vec<(&str, FnArg, &str)> = vec![
        (
            "checked",
            parse_quote! {#[prop(optional, into)] checked: Reactive<bool>},
            "                    checked=checked\n",
        ),
        (
            "disabled",
            parse_quote! {#[prop(optional, into)] disabled: Reactive<bool>},
            "                    disabled=disabled\n",
        ),
        (
            "form",
            parse_quote! {#[prop(optional, into)] form: MaybeProp<String>},
            "                    form=form\n",
        ),
        (
            "name",
            parse_quote! {#[prop(optional, into)] name: MaybeProp<String>},
            "                    name=name\n",
        ),
        (
            "readonly",
            parse_quote! {#[prop(optional, into)] readonly: MaybeProp<bool>},
            "                    readonly=readonly\n",
        ),
        (
            "required",
            parse_quote! {#[prop(optional, into)] required: Reactive<bool>},
            "                    required=required\n",
        ),
        (
            "value",
            parse_quote! {#[prop(optional, into)] value: MaybeProp<String>},
            "                    value=value\n",
        ),
    ];

    let a: Vec<(&str, FnArg, &str)> = vec![
        (
            "download",
            parse_quote! {#[prop(optional, into)] download: MaybeProp<String>},
            "                    download=move || download.get()\n",
        ),
        (
            "href",
            parse_quote! {#[prop(optional, into)] href: MaybeProp<String>},
            "                    href=move || href.get()\n",
        ),
        (
            "hreflang",
            parse_quote! {#[prop(optional, into)] hreflang: MaybeProp<String>},
            "                    hreflang=move || hreflang.get()\n",
        ),
        (
            "mimetype",
            parse_quote! {#[prop(optional, into)] mimetype: MaybeProp<String>},
            "                    type=move || mimetype.get()\n",
        ),
        (
            "ping",
            parse_quote! {#[prop(optional, into)] ping: MaybeProp<String>},
            "                    ping=move || ping.get()\n",
        ),
        (
            "referrerpolicy",
            parse_quote! {#[prop(optional, into)] referrerpolicy: MaybeProp<String>},
            "                    referrerpolicy=move || referrerpolicy.get()\n",
        ),
        (
            "rel",
            parse_quote! {#[prop(optional, into)] rel: MaybeProp<String>},
            "                    rel=move || rel.get()\n",
        ),
        (
            "target",
            parse_quote! {#[prop(optional, into)] target: MaybeProp<String>},
            "                    target=move || target.get()\n",
        ),
    ];

    let mut spreads = String::new();

    fn format_spreads(attr_type: &str, page: &str, spreads_buf: String) -> String {
        format!(
            r#"
            let {}_attrs{} = view! {{
                <{{..}}
                    {}
                />
            }};
"#,
            attr_type, page, spreads_buf
        )
    }

    for attr_type in attr.to_string().split(',').map(|i| i.trim()) {
        let mut spreads_buf: Vec<String> = vec![];
        let attrs = match attr_type {
            "global" => &global,
            "button" => &button,
            "td" => &td,
            "input" => &input,
            "details" => &details,
            "img" => &img,
            "th" => &th,
            "li" => &li,
            "ol" => &ol,
            "fieldset" => &fieldset,
            "checkbox" => &checkbox,
            "a" => &a,
            _ => {
                break;
            }
        };

        // get existing fn attrs
        let pats: Vec<syn::Pat> = sig
            .inputs
            .clone()
            .into_iter()
            .filter_map(|arg| match arg {
                syn::FnArg::Receiver(_) => None,
                syn::FnArg::Typed(syn::PatType { pat, .. }) => Some(*pat),
            })
            .collect();

        let idents: Vec<String> = pats
            .iter()
            .map(|pat| match pat {
                syn::Pat::Ident(pat) => pat.ident.to_string(),
                _ => "".to_string(),
            })
            .collect();

        for attr in attrs {
            // Skip if the prop is already defined
            if idents.contains(&attr.0.to_string()) {
                continue;
            }

            sig.inputs.push(attr.1.clone());
            spreads_buf.push(attr.2.to_string())
        }

        // Spreads can only hold 26 values
        if spreads_buf.len() > 26 {
            spreads
                .push_str(format_spreads(&attr_type, "_1", spreads_buf[0..26].concat()).as_str());
            spreads.push_str(format_spreads(&attr_type, "_2", spreads_buf[26..].concat()).as_str());
        } else {
            spreads.push_str(format_spreads(&attr_type, "", spreads_buf.concat()).as_str());
        }
    }

    let spreads: proc_macro2::TokenStream = spreads.parse().unwrap();
    let expanded = quote! {
        #(#attrs)*
        #vis #sig {
            #spreads
            #block
        }
    };

    TokenStream::from(expanded)
}
