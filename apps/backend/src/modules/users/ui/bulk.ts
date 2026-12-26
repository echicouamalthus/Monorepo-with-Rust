/** Les noms d'une sélection (M29) : trois au plus, puis « et N autres ». */
export function selectionNames(
    names: string[],
    t: (key: string, params?: Record<string, unknown>) => string,
    limit = 3,
): string {
    if (names.length <= limit) return names.join(', ');
    return t('users.bulk.names_more', { names: names.slice(0, limit).join(', '), count: names.length - limit });
}

/** Télécharge un texte en fichier CSV (UTF-8 avec BOM, pour Excel). */
export function downloadCsv(name: string, text: string) {
    const url = URL.createObjectURL(new Blob(['\ufeff', text], { type: 'text/csv;charset=utf-8' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = name;
    link.click();
    URL.revokeObjectURL(url);
}

/** Une cellule CSV, entre guillemets si besoin. */
export function csvCell(text: string): string {
    return /[",\n;]/.test(text) ? `"${text.replace(/"/g, '""')}"` : text;
}
