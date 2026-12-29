import MarkdownIt from "markdown-it";

// Only local formatting: the model cannot inject HTML, load assets or open links.
const markdown = new MarkdownIt({ html: false, breaks: true, linkify: false })
    .disable(["image", "link", "autolink"]);

export function renderReply(text: string): string {
    return markdown.render(text);
}

export function isInlineImage(url: string): boolean {
    return /^data:image\/(?:png|jpeg|webp);base64,[A-Za-z0-9+/]+=*$/.test(url);
}

export async function readAttachment(file: File): Promise<string> {
    if (!["image/png", "image/jpeg", "image/webp"].includes(file.type) ||
        file.size === 0 || file.size > 5 * 1024 * 1024) {
        throw new Error("Elige una imagen PNG, JPEG o WebP de hasta 5 MB.");
    }
    return new Promise((resolve, reject) => {
        const reader = new FileReader();
        const failed = () => reject(new Error("No se pudo leer la imagen."));
        reader.onerror = failed;
        reader.onabort = failed;
        reader.onload = () => {
            if (typeof reader.result === "string" && isInlineImage(reader.result)) resolve(reader.result);
            else failed();
        };
        reader.readAsDataURL(file);
    });
}
