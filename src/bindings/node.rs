use napi::bindgen_prelude::*;
use napi_derive::napi;

use crate::{
    HeadingItem, PreparedMarkdownPage, RenderOptions, prepare_markdown_page,
    render_markdown_with_options,
};

#[derive(Default)]
#[cfg_attr(test, allow(dead_code))]
#[napi(object)]
pub struct BindingRenderOptions {
    #[napi(ts_type = "readonly string[]")]
    pub internal_origins: Option<Vec<String>>,
    #[napi(ts_type = "'pelers' | 'placeholder'")]
    pub diagrams: Option<String>,
}

impl BindingRenderOptions {
    fn into_options(self) -> Result<RenderOptions> {
        Ok(RenderOptions {
            diagrams: super::diagrams(self.diagrams.as_deref()).map_err(Error::from_reason)?,
            internal_origins: self.internal_origins.unwrap_or_default(),
        })
    }
}

#[derive(Clone)]
#[cfg_attr(test, allow(dead_code))]
#[napi(object)]
pub struct BindingHeadingItem {
    pub id: String,
    pub text: String,
    pub level: u8,
}

#[derive(Clone)]
#[cfg_attr(test, allow(dead_code))]
#[napi(object)]
pub struct BindingPreparedMarkdownPage {
    pub html: String,
    pub headings: Vec<BindingHeadingItem>,
}

impl From<HeadingItem> for BindingHeadingItem {
    fn from(heading: HeadingItem) -> Self {
        Self {
            id: heading.id,
            text: heading.text,
            level: heading.level,
        }
    }
}

impl From<PreparedMarkdownPage> for BindingPreparedMarkdownPage {
    fn from(page: PreparedMarkdownPage) -> Self {
        Self {
            html: page.html,
            headings: page.headings.into_iter().map(Into::into).collect(),
        }
    }
}

#[napi(js_name = "renderMarkdown")]
#[cfg_attr(test, allow(dead_code))]
pub fn render(markdown: String, options: Option<BindingRenderOptions>) -> Result<String> {
    let options = options.unwrap_or_default();
    let render_options = options.into_options()?;
    render_markdown_with_options(&markdown, &render_options)
        .map_err(|error| Error::from_reason(error.to_string()))
}

fn responses(json: &str) -> Result<super::Responses> {
    super::responses(json).map_err(Error::from_reason)
}

#[napi(js_name = "renderMarkdownWithResponses")]
#[cfg_attr(test, allow(dead_code))]
pub fn render_with_responses(
    markdown: String,
    responses_json: String,
    options: Option<BindingRenderOptions>,
) -> Result<String> {
    let render_options = options.unwrap_or_default().into_options()?;
    let map = responses(&responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    crate::render_markdown_with_fetcher(&markdown, &fetch, &render_options)
        .map_err(|error| Error::from_reason(error.to_string()))
}

#[napi(js_name = "getUrls")]
#[cfg_attr(test, allow(dead_code))]
pub fn urls(markdown: String, responses_json: String) -> Result<Vec<String>> {
    let map = responses(&responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    crate::get_urls(&markdown, &fetch).map_err(|error| Error::from_reason(error.to_string()))
}

#[napi(js_name = "isMdrsPath")]
#[cfg_attr(test, allow(dead_code))]
pub fn is_path(path: String) -> bool {
    crate::is_mdrs_path(std::path::Path::new(&path))
}

#[napi(js_name = "prepareMarkdownPage")]
#[cfg_attr(test, allow(dead_code))]
pub fn prepare_page(
    markdown: String,
    options: Option<BindingRenderOptions>,
) -> Result<BindingPreparedMarkdownPage> {
    let options = options.unwrap_or_default();
    let render_options = options.into_options()?;
    prepare_markdown_page(&markdown, &render_options)
        .map(Into::into)
        .map_err(|error| Error::from_reason(error.to_string()))
}

#[napi(js_name = "prepareMarkdownPageWithResponses")]
#[cfg_attr(test, allow(dead_code))]
pub fn prepare_page_with_responses(
    markdown: String,
    responses_json: String,
    options: Option<BindingRenderOptions>,
) -> Result<BindingPreparedMarkdownPage> {
    let render_options = options.unwrap_or_default().into_options()?;
    let map = responses(&responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    crate::prepare_markdown_page_with_fetcher(&markdown, &fetch, &render_options)
        .map(Into::into)
        .map_err(|error| Error::from_reason(error.to_string()))
}

#[napi(js_name = "resolveDefines")]
#[cfg_attr(test, allow(dead_code))]
pub fn resolve(markdown: String) -> Result<String> {
    crate::resolve_defines(&markdown).map_err(|error| Error::from_reason(error.to_string()))
}

#[napi(js_name = "resolveDefinesWithResponses")]
#[cfg_attr(test, allow(dead_code))]
pub fn resolve_with_responses(markdown: String, responses_json: String) -> Result<String> {
    let map = responses(&responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    crate::resolve_defines_with_fetcher(&markdown, &fetch)
        .map_err(|error| Error::from_reason(error.to_string()))
}

#[napi(js_name = "renderMarkdownUnsafe")]
#[cfg_attr(test, allow(dead_code))]
pub fn render_unsafe(markdown: String, options: Option<BindingRenderOptions>) -> Result<String> {
    let options = options.unwrap_or_default().into_options()?;
    super::render_unsafe(&markdown, None, &options).map_err(Error::from_reason)
}

#[napi(js_name = "renderMarkdownUnsafeWithResponses")]
#[cfg_attr(test, allow(dead_code))]
pub fn render_unsafe_with_responses(
    markdown: String,
    responses_json: String,
    options: Option<BindingRenderOptions>,
) -> Result<String> {
    let options = options.unwrap_or_default().into_options()?;
    super::render_unsafe(&markdown, Some(&responses_json), &options).map_err(Error::from_reason)
}

#[napi(js_name = "getValidationUrls")]
#[cfg_attr(test, allow(dead_code))]
pub fn validation_urls(markdown: String, responses_json: String) -> Result<Vec<String>> {
    super::validation_urls(&markdown, Some(&responses_json)).map_err(Error::from_reason)
}

#[napi(js_name = "validateDefineForSaveWithResponses")]
#[cfg_attr(test, allow(dead_code))]
pub fn validation_with_responses(markdown: String, responses_json: String) -> Result<String> {
    super::validation_json(&markdown, Some(&responses_json)).map_err(Error::from_reason)
}

#[napi(js_name = "sanitizeHtml")]
#[cfg_attr(test, allow(dead_code))]
pub fn sanitize_html(html: String) -> String {
    crate::sanitize_html(&html)
}

#[napi(js_name = "sanitizeUrl")]
#[cfg_attr(test, allow(dead_code))]
pub fn sanitize_url(href: String) -> Option<String> {
    crate::sanitize_url(&href).map(str::to_owned)
}

#[napi(js_name = "decodeHtmlEntities")]
#[cfg_attr(test, allow(dead_code))]
pub fn decode_entities(text: String) -> String {
    crate::decode_html_entities(&text)
}

#[napi(js_name = "markdownToPlainText")]
#[cfg_attr(test, allow(dead_code))]
pub fn plain_text(markdown: String) -> String {
    crate::markdown_to_plain_text(&markdown)
}

#[napi(js_name = "usesLiveData")]
#[cfg_attr(test, allow(dead_code))]
pub fn live_data(markdown: String) -> bool {
    crate::uses_live_data(&markdown)
}

#[napi(js_name = "checkGetUrl")]
#[cfg_attr(test, allow(dead_code))]
pub fn get_url(value: String) -> Result<String> {
    crate::check_get_url(&value).map_err(Error::from_reason)
}

#[napi(js_name = "injectHeadingIds")]
#[cfg_attr(test, allow(dead_code))]
pub fn heading_ids(html: String) -> String {
    crate::inject_heading_ids(&html)
}

#[napi(js_name = "prefixHashLinks")]
#[cfg_attr(test, allow(dead_code))]
pub fn hash_links(html: String) -> String {
    crate::prefix_hash_links(&html)
}

#[napi(js_name = "extractHeadingsJson")]
#[cfg_attr(test, allow(dead_code))]
pub fn headings(html: String) -> String {
    super::headings_json(&html)
}

#[napi(js_name = "extractFrontmatterJson")]
#[cfg_attr(test, allow(dead_code))]
pub fn frontmatter(markdown: String) -> String {
    super::frontmatter_json(&markdown)
}

#[napi(js_name = "importPostDocumentJson")]
#[cfg_attr(test, allow(dead_code))]
pub fn imported(text: String) -> String {
    super::imported_json(&text)
}

#[napi(js_name = "extractDefineBlockJson")]
#[cfg_attr(test, allow(dead_code))]
pub fn define_block(markdown: String) -> String {
    super::define_block_json(&markdown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_binding_api_smoke() {
        assert!(is_path("README.mdrs".to_owned()));
        assert!(!is_path("README.md".to_owned()));

        let html = render("# Hello".to_owned(), None).expect("render should succeed");
        assert!(html.contains("<h1"));
        assert!(html.contains("Hello"));

        let page = prepare_page("# Title\n\n## Hello".to_owned(), None)
            .expect("page preparation should succeed");
        assert_eq!(page.headings.len(), 1);
        assert_eq!(page.headings[0].text, "Hello");

        let data = r#"{"https://data.example/author.json":{"data":{"name":"Ada"}}}"#;
        let source = ":::define\ngreeting: get('https://data.example/author.json', '.name')\n:::\n\n${greeting}";
        let html =
            render_with_responses(source.to_owned(), data.to_owned(), None).expect("data render");
        assert!(html.contains("Ada"));
        assert!(render_with_responses(source.to_owned(), "[]".to_owned(), None).is_err());

        assert_eq!(
            urls(source.to_owned(), "{}".to_owned()).expect("urls"),
            ["https://data.example/author.json"]
        );
        assert!(urls(source.to_owned(), "[]".to_owned()).is_err());

        let page = prepare_page_with_responses(source.to_owned(), data.to_owned(), None)
            .expect("data page preparation");
        assert!(page.html.contains("Ada"));

        let resolved = resolve(":::define\nname: 'Ada'\n:::\n\n${name}".to_owned())
            .expect("define resolution should succeed");
        assert!(resolved.contains("Ada"));
        let resolved = resolve_with_responses(source.to_owned(), data.to_owned())
            .expect("data define resolution should succeed");
        assert!(resolved.contains("Ada"));

        assert!(
            render_unsafe("# A".to_owned(), None)
                .expect("unsafe")
                .starts_with("<h1")
        );
        assert!(
            render_unsafe_with_responses(source.to_owned(), data.to_owned(), None)
                .expect("unsafe data")
                .contains("Ada")
        );
        assert_eq!(
            validation_urls(source.to_owned(), "{}".to_owned()).expect("validation urls"),
            ["https://data.example/author.json"]
        );
        assert!(
            validation_with_responses(source.to_owned(), data.to_owned())
                .expect("validation")
                .starts_with(r#"{"ok":true"#)
        );
        assert_eq!(sanitize_html("<script>x</script>".to_owned()), "");
        assert_eq!(sanitize_url("javascript:x".to_owned()), None);
        assert_eq!(decode_entities("&amp;".to_owned()), "&");
        assert_eq!(plain_text("**a**".to_owned()), "a");
        assert!(live_data(source.to_owned()));
        assert!(get_url("http://x.example".to_owned()).is_err());
        assert!(heading_ids("<h2>A</h2>".to_owned()).contains("id=\"mdrs-a\""));
        assert!(
            hash_links("<h2 id=\"mdrs-a\">A</h2><a href=\"#a\">a</a>".to_owned())
                .contains("\"#mdrs-a\"")
        );
        assert!(headings("<h2 id=\"a\">A</h2>".to_owned()).contains(r#""level":2"#));
        assert!(frontmatter("---\na: 1\n---\n".to_owned()).contains(r#""a":1"#));
        assert!(imported("---\ntitle: T\n---\n".to_owned()).contains(r#""title":"T""#));
        assert!(define_block(":::define\na: 1\n:::\n".to_owned()).contains(r#""raw":"a: 1""#));
    }
}
