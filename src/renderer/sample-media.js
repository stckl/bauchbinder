// Neutrales Beispiel-Foto (Umriss einer Person, bewusst nicht quadratisch - so sieht man den Zuschnitt).
// Für Vorschaubilder der Vorlagen und die Ausschnitt-Ansicht, solange noch kein eigenes Bild da ist.
export const SAMPLE_PHOTO = 'data:image/svg+xml,' + encodeURIComponent(
    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 240'><rect width='200' height='240' fill='#8FA3B8'/>" +
    "<circle cx='100' cy='96' r='42' fill='#E8EEF4'/><path d='M22 240c0-54 35-84 78-84s78 30 78 84z' fill='#E8EEF4'/></svg>");

// Beispiel-Logo: das Bauchbinder-Logo (App-Symbol ohne Rand). Für die Vorschaubilder der Hausvorlagen mit Logo
// und – auf Wunsch – für die Vorschauen in der App, solange noch kein eigenes Logo geladen ist. Nie auf Sendung.
export const SAMPLE_LOGO = 'data:image/svg+xml,' + encodeURIComponent(
    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='40 40 944 944'><defs><linearGradient id='bg' x1='0' y1='0' x2='0.35' y2='1'><stop offset='0' stop-color='#2A2F37'/><stop offset='1' stop-color='#0E1013'/></linearGradient><linearGradient id='name' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='#FFFFFF'/><stop offset='1' stop-color='#E4E8EE'/></linearGradient><radialGradient id='dot' cx='0.4' cy='0.35' r='0.7'><stop offset='0' stop-color='#FF6B70'/><stop offset='1' stop-color='#D9262D'/></radialGradient></defs><rect x='40' y='40' width='944' height='944' rx='214' fill='url(#bg)'/><rect x='41.5' y='41.5' width='941' height='941' rx='212.5' fill='none' stroke='#FFFFFF' stroke-opacity='0.10' stroke-width='3'/><circle cx='258' cy='268' r='62' fill='#D9262D' fill-opacity='0.25'/><circle cx='258' cy='268' r='44' fill='url(#dot)'/><rect x='176' y='548' width='44' height='276' rx='22' fill='#3DD68C'/><rect x='262' y='548' width='586' height='140' rx='30' fill='url(#name)'/><rect x='262' y='718' width='404' height='106' rx='26' fill='#8D97A5'/></svg>");
