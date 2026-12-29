export const formats = ['webp', 'jpeg', 'png'] as const;
export type Format = (typeof formats)[number];

export const formatNames: Record<Format, string> = {
    webp: 'WebP',
    jpeg: 'JPG',
    png: 'PNG',
};

export const imageMimeTypes = formats.map((format) => `image/${format}`);
