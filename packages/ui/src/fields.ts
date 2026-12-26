/**
 * Classes communes des champs (Text Input, Textarea, Select de la maquette, board « Atoms · Formulaires ») :
 * fond surface-raised, bordure 1 px border ; focus en inverse, erreur en danger (1,5 px).
 */
export const fieldClasses = [
    'w-full rounded-control border bg-surface-raised px-3.5 text-sm text-text-primary transition-colors duration-150 ease-out',
    'placeholder:text-text-muted focus:border-[1.5px] focus:border-inverse focus:outline-none',
    'disabled:cursor-not-allowed disabled:text-text-muted disabled:opacity-60',
    'read-only:border-border read-only:bg-transparent',
].join(' ');

export function stateClasses(invalid: boolean): string {
    return invalid ? 'border-[1.5px] border-danger focus:border-danger' : 'border-border';
}
