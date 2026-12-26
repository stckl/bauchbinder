// Adresse(n) dieses Rechners im Netzwerk - für Companion oder Weblinks auf einem zweiten Rechner.
// Virtuelle Netzwerkkarten (VPN, VirtualBox, Hyper-V, WSL, Docker ...) zählen nicht.
export function lanIps(max = 2) {
    try {
        const nets = window.require('os').networkInterfaces();
        const out = [];
        for (const [name, list] of Object.entries(nets)) {
            if (/virtual|vethernet|vmware|virtualbox|hyper-v|loopback|wsl|docker|tailscale|zerotier|bluetooth/i.test(name)) continue;
            for (const n of list || []) {
                if (n && !n.internal && (n.family === 'IPv4' || n.family === 4) && !n.address.startsWith('169.254.')) out.push(n.address);
            }
        }
        return out.slice(0, max);
    } catch (e) {
        return [];
    }
}
