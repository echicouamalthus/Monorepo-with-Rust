/** Réponse de `POST /admin/blog/images`. */
export interface UploadedImage {
    url: string;
    path: string;
}

function xsrfToken(): string {
    const cookie = document.cookie.split('; ').find((part) => part.startsWith('XSRF-TOKEN='));
    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

/**
 * Envoie une image hors d'Inertia (`fetch` ne lit pas le cookie CSRF tout seul, d'où l'en-tête).
 * Rejette avec une clé de traduction (celle du serveur pour une erreur de validation).
 */
export async function uploadImage(file: File): Promise<UploadedImage> {
    const body = new FormData();
    body.append('image', file);

    const response = await fetch('/admin/blog/images', {
        method: 'POST',
        body,
        headers: { Accept: 'application/json', 'X-XSRF-TOKEN': xsrfToken() },
        credentials: 'same-origin',
    });
    if (response.ok) {
        return (await response.json()) as UploadedImage;
    }
    if (response.status === 413) {
        throw new Error('blog.image.upload_too_large');
    }
    const payload = (await response.json().catch(() => null)) as { errors?: Record<string, string[]> } | null;
    throw new Error(payload?.errors?.image?.[0] ?? 'blog.image.upload_failed');
}
