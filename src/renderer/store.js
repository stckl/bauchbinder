import { reactive, ref } from 'vue';
import { buildCss } from './css-utils.js';
import { defaultDesign } from './design-model.js';

// Anfangszustand der Gestaltung samt dem daraus erzeugten CSS
const initialDesign = () => {
    const design = defaultDesign();
    design.unifiedCss = buildCss(design);
    return design;
};

export const state = reactive({
    isInternalUpdate: false,
    lowerthirds: [
        { uid: 'bbstart', name: 'Max Mustermann', title: 'Beispiel-Titel für Bauchbinde', image: null }
    ],
    design: initialDesign(),
    animation: {
        type: 'structured',
        duration: 1000,
        easing: 'easeInOutCirc',
        code: '',
        show: [{ selector: '.bauchbinde-box', properties: { opacity: [0, 1] }, duration: 1000, delay: 0, easing: 'easeInOutCirc' }],
        hide: [{ selector: '.bauchbinde-box', properties: { opacity: [1, 0] }, duration: 750, delay: 0, easing: 'easeInOutCirc' }],
        switchDelay: 750
    }
});

export const activeIndex = ref(-1);
export const animatingIndices = ref([]);
// Kennung der Bauchbinde, die ON AIR ist (bleibt beim Umsortieren richtig), und wann sie von selbst ausblendet
export const liveUid = ref(null);
export const autoHideAt = ref(null);
// Ablauf: automatisch ausblenden nach Sekunden (0 = aus)
// alle Gruppen (auch leere), kommt vom Hauptprozess
export const groupList = ref([]);
export const playout = reactive({ autoHide: 0, autoHideLast: 8 });
