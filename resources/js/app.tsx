import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

// Terapkan tema tersimpan (mode/gelap, aksen, kepadatan) sebelum render pertama.
if (typeof document !== 'undefined') {
    try {
        const tema = localStorage.getItem('tema');
        const gelap =
            tema === 'gelap' || (tema === 'sistem' && window.matchMedia('(prefers-color-scheme: dark)').matches);
        if (gelap) document.documentElement.classList.add('dark');
        const aksen = localStorage.getItem('aksen');
        document.documentElement.dataset.accent = !aksen || aksen === 'teal' ? 'emerald' : aksen;
        const kepadatan = localStorage.getItem('kepadatan');
        if (kepadatan) document.documentElement.dataset.density = kepadatan;
    } catch {
        // Penyimpanan tidak tersedia; tema bawaan dipakai.
    }
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
