// Pour le lint typé (oxlint), qui ne lit pas les `.vue` ; vue-tsc, lui, prend les vrais types.
declare module '*.vue' {
    import type { DefineComponent } from 'vue';

    const component: DefineComponent;
    export default component;
}
