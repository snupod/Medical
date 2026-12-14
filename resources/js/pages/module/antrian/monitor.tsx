import { Head, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { aliranPapan, ambilJson } from '../../../api';
import { isi, kamus } from '../../../bahasa';
import type { SharedProps } from '../../../types';

interface SedangDilayani {
    antrian: string | null;
    nama_pasien?: string;
    created_at: string | null;
}

interface PapanLoket {
    loket_id: number;
    loket_nama: string;
    loket_kategori: string;
    poli_nama: string;
    sedang_dilayani: SedangDilayani | null;
    total_hari_ini: number;
}

interface Pengumuman {
    antrian: string | null;
    loket_key: string;
    tujuan: string;
    nama_pasien?: string;
    kategori: string;
}

interface BalasanAntrian {
    success: boolean;
    data: PapanLoket[];
    force_announce_data: Pengumuman | null;
    timestamp: string;
    tanggal: string;
}

interface PropsMonitor {
    settings: { nama: string; alamat: string; video_id: string | null };
    category: string;
    category_label: string;
    loket_filter: string;
    initialQueueData: BalasanAntrian;
}

const WARNA_KATEGORI: Record<string, string> = {
    pendaftaran: 'bg-blue-600',
    perawat: 'bg-emerald-600',
    dokter: 'bg-teal-600',
};

function tanggalLokal(): string {
    const sekarang = new Date();
    const bulan = String(sekarang.getMonth() + 1).padStart(2, '0');
    const hari = String(sekarang.getDate()).padStart(2, '0');
    return `${sekarang.getFullYear()}-${bulan}-${hari}`;
}

export default function Monitor(props: PropsMonitor) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';

    // Token monitor publik dari URL (atau sesi terakhir): membolehkan SSE + data tanpa login.
    const [tokenMonitor] = useState<string | undefined>(() => {
        const dariUrl = new URLSearchParams(window.location.search).get('token');
        if (dariUrl) {
            try {
                window.sessionStorage.setItem('monitor_token', dariUrl);
            } catch {
                // Penyimpanan sesi tidak tersedia; token URL tetap dipakai sesi ini.
            }
            return dariUrl;
        }
        try {
            return window.sessionStorage.getItem('monitor_token') ?? undefined;
        } catch {
            return undefined;
        }
    });

    const [papan, setPapan] = useState<PapanLoket[]>(props.initialQueueData?.data ?? []);
    const [pengumuman, setPengumuman] = useState<Pengumuman | null>(null);
    const [aliranHidup, setAliranHidup] = useState(false);
    const [suaraAktif, setSuaraAktif] = useState(false);
    const [layarPenuh, setLayarPenuh] = useState(false);
    const [sekarang, setSekarang] = useState(new Date());
    const timerPengumuman = useRef<number | null>(null);

    useEffect(() => {
        const id = window.setInterval(() => setSekarang(new Date()), 1000);
        return () => window.clearInterval(id);
    }, []);

    const bicara = (p: Pengumuman) => {
        try {
            if (!('speechSynthesis' in window)) return;
            window.speechSynthesis.cancel();
            const teks = p.nama_pasien
                ? isi(s.teksPanggilan, { antrian: p.antrian ?? '', nama: p.nama_pasien, tujuan: p.tujuan })
                : isi(s.teksPanggilanRingkas, { antrian: p.antrian ?? '', tujuan: p.tujuan });
            const suara = new SpeechSynthesisUtterance(teks);
            suara.lang = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';
            suara.rate = 0.95;
            window.speechSynthesis.speak(suara);
        } catch {
            // Suara gagal tidak boleh mengganggu tampilan panggilan.
        }
    };

    const tampilkanPengumuman = (p: Pengumuman) => {
        setPengumuman(p);
        bicara(p);
        if (timerPengumuman.current !== null) window.clearTimeout(timerPengumuman.current);
        timerPengumuman.current = window.setTimeout(() => {
            timerPengumuman.current = null;
            setPengumuman(null);
        }, 9000);
    };

    const muatAntrian = async () => {
        try {
            const ujung = tokenMonitor ? '/monitor/data' : '/api/antrian/data';
            const tokenQuery = tokenMonitor ? `&token=${encodeURIComponent(tokenMonitor)}` : '';
            const balasan = await ambilJson<BalasanAntrian>(
                `${ujung}?loket=${encodeURIComponent(props.loket_filter)}${tokenQuery}`,
            );
            if (Array.isArray(balasan?.data)) setPapan(balasan.data);
            if (balasan?.force_announce_data) tampilkanPengumuman(balasan.force_announce_data);
        } catch {
            // Data terakhir tetap ditampilkan bila sumber gagal.
        }
    };

    // Live: setiap pengumuman papan memicu satu muat ulang data monitor (debounce 500ms).
    useEffect(() => {
        let timer: number | null = null;
        const tutup = aliranPapan(
            tanggalLokal(),
            () => {
                if (timer !== null) return;
                timer = window.setTimeout(() => {
                    timer = null;
                    void muatAntrian();
                }, 500);
            },
            setAliranHidup,
            tokenMonitor,
        );
        return () => {
            if (timer !== null) window.clearTimeout(timer);
            tutup();
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    // Cadangan: polling pelan hanya selama aliran SSE tidak tersambung.
    useEffect(() => {
        if (aliranHidup) return;
        const id = window.setInterval(() => void muatAntrian(), 15000);
        return () => window.clearInterval(id);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [aliranHidup]);

    const aktifkanSuara = () => {
        try {
            if ('speechSynthesis' in window) {
                const suara = new SpeechSynthesisUtterance('');
                window.speechSynthesis.speak(suara);
            }
        } catch {
            // Tombol tetap menandai suara aktif untuk percobaan berikut.
        }
        setSuaraAktif(true);
    };

    const toggleLayarPenuh = () => {
        if (document.fullscreenElement) {
            void document.exitFullscreen();
            setLayarPenuh(false);
        } else {
            void document.documentElement.requestFullscreen();
            setLayarPenuh(true);
        }
    };

    const ukuranAngka = papan.length <= 1 ? 'text-8xl' : papan.length === 2 ? 'text-7xl' : 'text-6xl';
    const videoId = props.settings?.video_id;

    return (
        <div className="flex min-h-screen flex-col bg-stone-100 font-sans text-stone-900 dark:bg-stone-950 dark:text-stone-100">
            <Head title={`${s.panggilanAntrian} - ${props.settings?.nama ?? 'Medisarva'}`} />

            <header className="flex flex-wrap items-center justify-between gap-3 bg-white px-6 py-4 shadow-md dark:bg-stone-900">
                <div className="flex items-center gap-4">
                    <span
                        className={`size-3 shrink-0 rounded-full ${
                            aliranHidup ? 'animate-pulse bg-emerald-500' : 'bg-stone-300'
                        }`}
                        title={aliranHidup ? s.papanLangsung : s.papanTerputus}
                    />
                    <div>
                        <h1 className="text-2xl font-bold tracking-wider uppercase">
                            {props.settings?.nama || 'Medisarva'}
                        </h1>
                        <p className="text-sm tracking-widest text-stone-500 uppercase">{props.category_label}</p>
                    </div>
                </div>
                <div className="flex items-center gap-4">
                    <div className="text-right">
                        <p className="font-mono text-3xl leading-none font-bold">
                            {sekarang.toLocaleTimeString(locale, { hour12: false })}
                        </p>
                        <p className="mt-1 text-xs font-semibold tracking-wider text-stone-500 uppercase">
                            {sekarang.toLocaleDateString(locale, {
                                weekday: 'long',
                                day: 'numeric',
                                month: 'long',
                                year: 'numeric',
                            })}
                        </p>
                    </div>
                    {!suaraAktif ? (
                        <button
                            type="button"
                            onClick={aktifkanSuara}
                            className="inline-flex cursor-pointer items-center gap-2 rounded-lg border border-orange-500 px-3 py-2 text-sm font-medium text-orange-600 transition-colors hover:bg-orange-50 dark:hover:bg-orange-950/30"
                        >
                            <i className="fa-solid fa-volume-high" aria-hidden="true" />
                            {s.aktifkanSuara}
                        </button>
                    ) : null}
                    <button
                        type="button"
                        onClick={toggleLayarPenuh}
                        aria-label="Fullscreen"
                        title="Fullscreen"
                        className="cursor-pointer rounded-lg p-2 text-stone-400 transition-colors hover:bg-stone-100 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i
                            className={`fa-solid ${layarPenuh ? 'fa-compress' : 'fa-expand'} text-lg`}
                            aria-hidden="true"
                        />
                    </button>
                </div>
            </header>

            <main className="flex flex-1 flex-col gap-4 overflow-hidden p-4 lg:flex-row">
                <div className="relative flex min-w-0 flex-1 flex-col gap-4">
                    <div className="relative min-h-64 flex-1 overflow-hidden rounded-xl bg-black shadow-lg">
                        {videoId ? (
                            <iframe
                                className="pointer-events-none absolute inset-0 h-full w-full"
                                src={`https://www.youtube.com/embed/${videoId}?autoplay=1&mute=1&controls=0&loop=1&playlist=${videoId}&showinfo=0&rel=0&iv_load_policy=3&modestbranding=1`}
                                title="Monitor"
                                allow="autoplay; encrypted-media"
                            />
                        ) : (
                            <div className="absolute inset-0 flex flex-col items-center justify-center gap-3 bg-gradient-to-br from-teal-700 via-teal-600 to-cyan-600 px-8 text-center text-white">
                                <i className="fa-solid fa-hospital text-7xl opacity-90" aria-hidden="true" />
                                <p className="text-3xl font-bold tracking-wide uppercase">{props.settings?.nama}</p>
                                {props.settings?.alamat ? (
                                    <p className="max-w-xl text-sm text-white/80">{props.settings.alamat}</p>
                                ) : null}
                            </div>
                        )}
                        <div className="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/40 to-transparent" />

                        {pengumuman ? (
                            <button
                                type="button"
                                onClick={() => setPengumuman(null)}
                                className="absolute inset-0 z-10 flex cursor-pointer items-center justify-center bg-black/50 p-6 backdrop-blur-[2px]"
                                aria-label={s.tutup}
                            >
                                <span className="block w-full max-w-3xl rounded-3xl border-4 border-teal-500 bg-white/95 p-10 text-center shadow-2xl dark:bg-stone-900/95">
                                    <span className="mb-3 block text-2xl font-bold tracking-[0.3em] text-stone-500 uppercase">
                                        {s.panggilanAntrian}
                                    </span>
                                    <span className="mb-4 block font-mono text-8xl leading-none font-black text-teal-600 md:text-9xl">
                                        {pengumuman.antrian || '—'}
                                    </span>
                                    {pengumuman.nama_pasien ? (
                                        <>
                                            <span className="block text-2xl font-bold md:text-3xl">
                                                {pengumuman.nama_pasien}
                                            </span>
                                            <span className="mx-auto my-4 block h-1 w-32 rounded-full bg-stone-200" />
                                        </>
                                    ) : null}
                                    <span className="block text-xl text-stone-600 dark:text-stone-300 md:text-2xl">
                                        {s.silakanMenuju}{' '}
                                        <span className="font-bold text-teal-700 dark:text-teal-300">
                                            {pengumuman.tujuan}
                                        </span>
                                    </span>
                                </span>
                            </button>
                        ) : null}
                    </div>

                    <div className="flex items-center gap-3 rounded-xl bg-white px-4 py-3 shadow-sm dark:bg-stone-900">
                        <i className="fa-solid fa-bullhorn shrink-0 text-teal-600" aria-hidden="true" />
                        <p className="truncate text-sm font-medium text-stone-700 md:text-base dark:text-stone-200">
                            {isi(s.sambutanMonitor, { nama: props.settings?.nama ?? 'Medisarva' })}
                        </p>
                    </div>
                </div>

                <div className="flex w-full flex-col gap-4 overflow-y-auto lg:w-[26rem] lg:shrink-0">
                    {papan.map((loket) => (
                        <section
                            key={loket.loket_id}
                            className="overflow-hidden rounded-xl border border-stone-200 bg-white shadow-md dark:border-stone-800 dark:bg-stone-900"
                        >
                            <div
                                className={`px-4 py-2.5 text-center text-white ${WARNA_KATEGORI[loket.loket_kategori.toLowerCase()] ?? 'bg-stone-500'}`}
                            >
                                <h2 className="truncate text-lg font-bold tracking-wide uppercase">
                                    {loket.loket_nama}
                                </h2>
                                <p className="truncate text-xs text-white/85">{loket.poli_nama}</p>
                            </div>
                            <div className="px-4 py-5 text-center">
                                <p className="mb-2 flex items-center justify-center gap-2 text-xs font-semibold tracking-[0.25em] text-stone-500 uppercase">
                                    <i className="fa-solid fa-bell" aria-hidden="true" />
                                    {s.sedangDilayani}
                                </p>
                                <p
                                    className={`font-mono leading-none font-black text-teal-700 dark:text-teal-300 ${ukuranAngka}`}
                                >
                                    {loket.sedang_dilayani?.antrian || '—'}
                                </p>
                                <p className="mt-3 truncate text-xl font-semibold">
                                    {loket.sedang_dilayani?.antrian
                                        ? (loket.sedang_dilayani.nama_pasien ?? '')
                                        : s.belumAdaAntrian}
                                </p>
                            </div>
                            <div className="flex items-center justify-between border-t border-stone-100 px-4 py-2.5 text-sm text-stone-500 dark:border-stone-800">
                                <span className="flex items-center gap-2">
                                    <i className="fa-solid fa-user-clock text-teal-600" aria-hidden="true" />
                                    {s.totalHariIni}
                                </span>
                                <span className="font-mono font-bold text-stone-800 dark:text-stone-100">
                                    {loket.total_hari_ini}
                                </span>
                            </div>
                        </section>
                    ))}
                    {papan.length === 0 ? (
                        <p className="rounded-xl bg-white px-4 py-10 text-center text-stone-500 shadow-sm dark:bg-stone-900">
                            {s.belumAdaAntrian}
                        </p>
                    ) : null}
                </div>
            </main>
        </div>
    );
}
