const MAX_PASSES = 11;

async function collect(api, markdown, fetcher) {
  const responses = {};
  for (let pass = 0; pass < MAX_PASSES; pass += 1) {
    const missing = api
      .getUrls(markdown, JSON.stringify(responses))
      .filter((url) => !Object.hasOwn(responses, url));
    if (missing.length === 0) break;
    await Promise.all(
      missing.map(async (url) => {
        try {
          responses[url] = { data: await fetcher(url) };
        } catch (error) {
          responses[url] = {
            error: error instanceof Error ? error.message : String(error),
          };
        }
      }),
    );
  }
  return JSON.stringify(responses);
}

export function withFetcher(api) {
  return {
    renderMarkdownWithFetcher: async (markdown, fetcher, options) =>
      api.renderMarkdownWithResponses(
        markdown,
        await collect(api, markdown, fetcher),
        options,
      ),
    prepareMarkdownPageWithFetcher: async (markdown, fetcher, options) =>
      api.prepareMarkdownPageWithResponses(
        markdown,
        await collect(api, markdown, fetcher),
        options,
      ),
    resolveDefinesWithFetcher: async (markdown, fetcher) =>
      api.resolveDefinesWithResponses(
        markdown,
        await collect(api, markdown, fetcher),
      ),
  };
}
