# Media and embeds

## Video with the image syntax

Images and videos share one syntax: `![alt](source "title")`. A source ending in `.mp4` or `.webm` (query strings and fragments allowed) renders a `<video>` with controls; anything else renders an image.

```mdrs
![Product demo](https://cdn.my-site.example/blog/my-post/videos/product-demo.webm "Product demo")
```

```html
<video
    controls
    preload="metadata"
    playsinline
    src="https://cdn.my-site.example/blog/my-post/videos/product-demo.webm"
    title="Product demo"
    aria-label="Product demo"></video>
```

The alt text becomes the video's `aria-label`.

## Post images: AVIF with a WebP fallback

An image stored as an AVIF file with a WebP sibling gets a fallback. When the source matches `https://<host>/blog/<slug>/images/<name>.avif` (or `https://<host>/staging/blog/<uuid>/images/<name>.avif`), MDRS renders a `<picture>`:

```mdrs
![Architecture overview](https://cdn.my-site.example/blog/my-post/images/architecture-overview.avif "Architecture overview")
```

```html
<picture
    ><source
        srcset="https://cdn.my-site.example/blog/my-post/images/architecture-overview.avif"
        type="image/avif" />
    <img
        src="https://cdn.my-site.example/blog/my-post/images/architecture-overview.webp"
        alt="Architecture overview"
        title="Architecture overview"
        loading="lazy"
        decoding="async"
/></picture>
```

Any other image URL renders a plain `<img>` ([Links and images](../01-markdown/03-links-and-images.md#images)).

## `:::embed`

A single line, without a closing `:::`, embeds a video or a pen in a responsive 16:9 frame:

```mdrs
:::embed url="https://youtu.be/VyPwEZTIpVc"

:::embed url="https://www.youtube.com/watch?v=VyPwEZTIpVc"

:::embed url="https://codepen.io/user/pen/abcdef"
```

| Provider | Recognised URLs | Embedded as |
| --- | --- | --- |
| YouTube | `youtube.com/watch?v=…`, `youtube.com/shorts/…`, `youtube.com/embed/…`, `youtu.be/…` (`www.` and `m.` included) | `https://www.youtube.com/embed/<id>` |
| CodePen | `codepen.io/<user>/pen/<id>` | `https://codepen.io/<user>/embed/<id>?default-tab=result` |

```html
<div class="mdrs-embed">
    <iframe
        src="https://www.youtube.com/embed/VyPwEZTIpVc"
        loading="lazy"
        allowfullscreen
        title="Embedded content"></iframe>
</div>
```

Other URLs fall back to a plain external link that opens in a new tab. A URL that isn't `http(s)` renders as plain text, and a missing `url` renders `:::embed requires url="..."`.

```mdrs
:::embed url="https://example.com/some-video"
```

```html
<a
    href="https://example.com/some-video"
    target="_blank"
    rel="noopener noreferrer"
    >https://example.com/some-video</a
>
```

Extra query parameters such as `?si=…` or `&t=30s` are not carried into the embed.

Source: `src/inline.rs` (`is_video`, `is_post_image`, `image_html`), `src/containers.rs` (embeds), `src/sanitize.rs` (iframe allowlist).

---

[← Task states](08-task-states.md) · [Syntax reference](../README.md) · [Documentation index](../../README.md) · [Math →](10-math.md)
