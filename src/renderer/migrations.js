import { PRESETS } from './animation-presets.js';
import { buildCss, parseCssToProperties } from './css-utils.js';

export function migrateOldData(data, manualFonts = null) {
    if (!data) return null;

    // Check if it's the VERY old format (Metro_2025.json, gft2025.json, etc.)
    const isVeryOld = data.lowerthirds && data.design && !data.design.unifiedCss && data.design.white;

    if (isVeryOld) {
        console.log("[Migration] Converting very old data format...");
        const oldDesign = data.design;
        const oldAnimation = data.animation || { type: 'fade', duration: 750, easing: 'easeInOutCirc' };

        // 1. Initialize new structure
        const newDesign = {
            white: {
                width: parseFloat(oldDesign.white.width) || 10,
                left: parseFloat(oldDesign.white.left) || 5,
                bottom: parseFloat(oldDesign.white.bottom) || 7,
                height: parseFloat(oldDesign.white.height) || 0,
                fixedWidth: (parseFloat(oldDesign.white.width) > 0),
                fixedHeight: (parseFloat(oldDesign.white.height) > 0),
                color: oldDesign.white.color || 'rgba(255,255,255,0.8)',
                paddingTop: parseFloat(oldDesign.white.paddingv) || 2.6,
                paddingRight: parseFloat(oldDesign.white.paddingh) || 5,
                paddingBottom: parseFloat(oldDesign.white.paddingv) || 2.6,
                paddingLeft: parseFloat(oldDesign.white.paddingh) || 5,
                borderradius: parseFloat(oldDesign.white.borderradius) || 0,
                divalign: parseInt(oldDesign.white.divalign) || 0,
                textalign: parseInt(oldDesign.white.textalign) || 0,
                overflow: 'hidden',
                textOverflow: 'visible',
                flexAlign: 'center',
                flexJustify: 'center',
                flexGap: 2,
                imageHeight: true,
                imageManualHeight: 10,
                borderStyle: 'none',
                borderWidth: 0,
                borderColor: '#000000'
            },
            container: {
                left: { enabled: false, value: 0 },
                right: { enabled: false, value: 0 },
                top: { enabled: false, value: 0 },
                bottom: { enabled: true, value: parseFloat(oldDesign.white.bottom) || 7 },
                width: { enabled: false, value: 100 },
                height: { enabled: false, value: 100 }
            },
            layoutOrder: [
                { id: '.logo', name: 'Bild (Global)', alignSelf: 'auto' },
                { id: '.image', name: 'Bild (Bauchbinde)', alignSelf: 'auto' },
                { id: '.text', name: 'Text', alignSelf: 'auto' }
            ],
            logoStyle: { height: 10, width: 0, radius: 0, opacity: 1, marginLeft: 0, marginRight: 0, position: 'static', x: 0, y: 0, fitHeight: false },
            imageStyle: { height: 10, width: 0, radius: 0, opacity: 1, marginLeft: 0, marginRight: 0, position: 'static', x: 0, y: 0, fitHeight: false },
            textStyle: { marginTop: 0, marginRight: 0, marginBottom: 0, marginLeft: 0, borderStyle: 'none', borderWidth: 0, borderColor: '#000000', borderRadius: 0 },
            h1: {
                fontfamily: oldDesign.h1?.fontfamily || 'Helvetica, sans-serif',
                fontweight: oldDesign.h1?.bold ? 'bold' : 'normal',
                texttransform: 'none',
                fontvariant: 'normal',
                fontsize: parseFloat(oldDesign.h1?.fontsize) || 5,
                italic: oldDesign.h1?.italic || false,
                color: oldDesign.h1?.color || '#000000',
                backgroundColor: 'transparent',
                borderRadius: 0,
                borderStyle: 'none',
                borderWidth: 0,
                borderColor: '#000000',
                marginTop: 0, marginRight: 0, marginBottom: 0, marginLeft: 0,
                paddingTop: 0, paddingRight: 0, paddingBottom: 0, paddingLeft: 0
            },
            h2: {
                fontfamily: oldDesign.h2?.fontfamily || 'Helvetica, sans-serif',
                fontweight: oldDesign.h2?.bold ? 'bold' : 'normal',
                texttransform: 'none',
                fontvariant: 'normal',
                fontsize: parseFloat(oldDesign.h2?.fontsize) || 3.7,
                italic: oldDesign.h2?.italic || false,
                color: oldDesign.h2?.color || '#000000',
                backgroundColor: 'transparent',
                borderRadius: 0,
                borderStyle: 'none',
                borderWidth: 0,
                borderColor: '#000000',
                marginTop: 0, marginRight: 0, marginBottom: 0, marginLeft: 0,
                paddingTop: 0, paddingRight: 0, paddingBottom: 0, paddingLeft: 0
            },
            customFonts: oldDesign.customFonts || [],
            logo: oldDesign.logo || null,
            unifiedCss: ''
        };

        // 2. Map Animation
        const newAnimation = {
            type: 'structured',
            duration: parseInt(oldAnimation.duration) || 1000,
            easing: oldAnimation.easing || 'easeInOutCirc',
            code: '',
            show: [],
            hide: [],
            switchDelay: 750
        };

        const preset = PRESETS[oldAnimation.type] || PRESETS.fade;
        newAnimation.show = JSON.parse(JSON.stringify(preset.show));
        newAnimation.hide = JSON.parse(JSON.stringify(preset.hide));

        // 3. Handle Custom CSS and map back properties
        if (oldDesign.customcss) {
            console.log("[Migration] Parsing custom CSS for native properties...");
            parseCssToProperties(oldDesign.customcss, newDesign, manualFonts);
            
            // Rebuild unified CSS with remaining custom part
            newDesign.unifiedCss = buildCss(newDesign) + "\n/* CUSTOM */\n" + (oldDesign.customcss || '');
        } else {
            newDesign.unifiedCss = buildCss(newDesign);
        }

        return {
            lowerthirds: data.lowerthirds,
            design: newDesign,
            animation: newAnimation
        };
    }

    // Handle middle-aged format (already has unifiedCss but maybe missing container)
    if (data.design && !data.design.container) {
        console.log("[Migration] Adding missing container to design...");
        data.design.container = {
            left: { enabled: false, value: 0 },
            right: { enabled: false, value: 0 },
            top: { enabled: false, value: 0 },
            bottom: { enabled: true, value: parseFloat(data.design.white?.bottom) || 7 },
            width: { enabled: false, value: 100 },
            height: { enabled: false, value: 100 }
        };
    }

    return data;
}
