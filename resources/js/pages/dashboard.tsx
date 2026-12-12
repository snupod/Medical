import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { isi, kamus } from '../bahasa';
import { Flash } from '../components/Controls';
import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

const WARNA_DONUT = ['#0f766e', '#0284c7', '#1d4ed8', '#22d3ee', '#d6d3d1'];

function IkonStatistik({ jenis }: { jenis: 'peran' | 'izin' | 'modul' | 'fasilitas' }) {
    const kelas = {
        peran: 'fa-solid fa-shield-halved',
        izin: 'fa-solid fa-key',
        modul: 'fa-solid fa-grip',
        fasilitas: 'fa-solid fa-building',
    }[jenis];
    return (
        <i className={`${kelas} text-lg transition-transform duration-200 group-hover:scale-110`} aria-hidden="true" />
    );
}

function KartuStatistik({
    label,
    nilai,
    keterangan,
    ikon,
    wadahIkon,
}: {
    label: string;
    nilai: string;
    keterangan: string;
    ikon: 'peran' | 'izin' | 'modul' | 'fasilitas';
    wadahIkon: string;
}) {
    return (
        <div className="group rounded-xl border border-stone-200 bg-white p-5 shadow-sm transition-shadow hover:shadow-md dark:border-stone-800 dark:bg-stone-900">
            <div className="flex items-start justify-between gap-3">
                <p className="text-sm text-stone-500">{label}</p>
                <span className={`flex size-10 shrink-0 items-center justify-center rounded-lg ${wadahIkon}`}>
                    <IkonStatistik jenis={ikon} />
                </span>
            </div>
            <p className="mt-1 text-2xl font-bold">{nilai}</p>
            <p className="mt-1 line-clamp-1 text-xs text-stone-500" title={keterangan}>
                {keterangan}
            </p>
        </div>
    );
}

function Panel({ judul, subjudul, children }: { judul: string; subjudul: string; children: ReactNode }) {
    return (
        <section className="rounded-xl border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
            <h2 className="font-semibold">{judul}</h2>
            <p className="mt-0.5 text-sm text-stone-500">{subjudul}</p>
            <div className="mt-4">{children}</div>
        </section>
    );
}

export default function Dashboard() {
    const { auth, fasilitas, tampilan, web_setting } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';
    const izin = auth.permissions;
    const izinSet = new Set(izin);

    const perKategori = [
        ...izin.reduce(
            (peta, izinItem) => peta.set(izinItem.split('.')[0], (peta.get(izinItem.split('.')[0]) ?? 0) + 1),
            new Map<string, number>(),
        ),
    ]
        .map(([label, jumlah]) => ({ label, jumlah }))
        .sort((a, b) => b.jumlah - a.jumlah);
    const maksKategori = perKategori[0]?.jumlah ?? 1;

    const segmenDonut = [
        ...perKategori.slice(0, 4),
        ...(perKategori.length > 4
            ? [{ label: s.lainnya, jumlah: perKategori.slice(4).reduce((total, k) => total + k.jumlah, 0) }]
            : []),
    ];
    const keliling = 2 * Math.PI * 54;
    let terpakai = 0;
    const ruasDonut = segmenDonut.map((segmen, i) => {
        const panjang = (segmen.jumlah / Math.max(izin.length, 1)) * keliling;
        const ruas = { ...segmen, warna: WARNA_DONUT[i], panjang, offset: keliling * 0.25 - terpakai };
        terpakai += panjang;
        return ruas;
    });

    const kartuAkses = [
        {
            judul: s.pengaturan,
            isi: s.aksesPengaturanDesc,
            href: '/pengaturan',
            tampil: izinSet.has('settings.view'),
        },
        {
            judul: s.poli,
            isi: s.aksesPoliDesc,
            href: '/datamaster/medis/poli',
            tampil: izinSet.has('master_data.view'),
        },
        {
            judul: s.asuransi,
            isi: s.aksesAsuransiDesc,
            href: '/datamaster/umum/asuransi',
            tampil: izinSet.has('master_data.view'),
        },
    ].filter((k) => k.tampil);

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.dasbor}</h1>
            <p className="mt-1 text-sm text-stone-500">
                {isi(s.selamatDatang, { nama: auth.user?.name ?? 'pengguna' })} {s.ringkasanHariIni}
                {fasilitas ? ` ${isi(s.andaBeradaDi, { nama: fasilitas.nama, jenis: fasilitas.jenis_label })}` : ''}
                {web_setting?.nama ? ` ${isi(s.aplikasiLabel, { nama: web_setting.nama })}` : ''}
            </p>

            <div className="mt-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <KartuStatistik
                    label={s.statPeran}
                    nilai={String(auth.user?.roles.length ?? 0)}
                    keterangan={(auth.user?.roles ?? []).join(', ') || s.belumPeran}
                    ikon="peran"
                    wadahIkon="bg-teal-50 text-teal-700"
                />
                <KartuStatistik
                    label={s.statIzin}
                    nilai={izin.length.toLocaleString(locale)}
                    keterangan={isi(s.kategoriIzinCount, { n: perKategori.length })}
                    ikon="izin"
                    wadahIkon="bg-sky-50 text-sky-700"
                />
                <KartuStatistik
                    label={s.statModul}
                    nilai={String(fasilitas?.modul.length ?? 0)}
                    keterangan={fasilitas ? isi(s.instalasi, { kode: fasilitas.kode }) : s.belumFasilitas}
                    ikon="modul"
                    wadahIkon="bg-blue-50 text-blue-700"
                />
                <KartuStatistik
                    label={s.statFasilitas}
                    nilai={fasilitas?.kode ?? '—'}
                    keterangan={fasilitas ? `${fasilitas.nama} · ${fasilitas.jenis_label}` : s.aturDiPengaturan}
                    ikon="fasilitas"
                    wadahIkon="bg-cyan-50 text-cyan-700"
                />
            </div>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-3">
                <div className="space-y-4 lg:col-span-2">
                    <Panel judul={s.panelIzinKategori} subjudul={s.panelIzinKategoriSub}>
                        {perKategori.length > 0 ? (
                            <div className="space-y-3">
                                {perKategori.slice(0, 8).map((k) => (
                                    <div key={k.label} className="flex items-center gap-3 text-sm">
                                        <span
                                            className="w-36 shrink-0 truncate font-medium text-stone-700"
                                            title={k.label}
                                        >
                                            {k.label}
                                        </span>
                                        <span className="h-2.5 flex-1 overflow-hidden rounded-full bg-stone-100 dark:bg-stone-800">
                                            <span
                                                className="block h-full rounded-full bg-gradient-to-r from-blue-700 via-cyan-600 to-teal-500"
                                                style={{ width: `${Math.round((k.jumlah / maksKategori) * 100)}%` }}
                                            />
                                        </span>
                                        <span className="w-10 shrink-0 text-right font-semibold">{k.jumlah}</span>
                                    </div>
                                ))}
                            </div>
                        ) : (
                            <p className="text-sm text-stone-500">{s.belumIzin}</p>
                        )}
                    </Panel>

                    {kartuAkses.length > 0 ? (
                        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                            {kartuAkses.map((k) => (
                                <Link
                                    key={k.href}
                                    href={k.href}
                                    className="rounded-xl border border-stone-200 bg-white p-5 shadow-sm transition hover:border-teal-500 hover:shadow dark:border-stone-800 dark:bg-stone-900"
                                >
                                    <h3 className="font-semibold">{k.judul}</h3>
                                    <p className="mt-1 text-sm text-stone-600">{k.isi}</p>
                                    <p className="mt-3 text-sm font-medium text-teal-700">{s.bukaHalaman}</p>
                                </Link>
                            ))}
                        </div>
                    ) : (
                        <p className="rounded-xl border border-stone-200 bg-white p-5 text-sm text-stone-600 shadow-sm">
                            {s.belumIzinPilot}
                        </p>
                    )}
                </div>

                <div className="space-y-4">
                    <Panel judul={s.panelKategoriJudul} subjudul={s.panelKategoriSub}>
                        {izin.length > 0 ? (
                            <div className="flex flex-wrap items-center gap-5">
                                <div className="relative size-[140px] shrink-0">
                                    <svg viewBox="0 0 140 140" className="size-full -rotate-90">
                                        <circle
                                            cx="70"
                                            cy="70"
                                            r="54"
                                            fill="none"
                                            stroke="currentColor"
                                            strokeWidth="20"
                                            className="text-stone-100 dark:text-stone-800"
                                        />
                                        {ruasDonut.map((r) => (
                                            <circle
                                                key={r.label}
                                                cx="70"
                                                cy="70"
                                                r="54"
                                                fill="none"
                                                stroke={r.warna}
                                                strokeWidth="20"
                                                strokeDasharray={`${r.panjang} ${keliling - r.panjang}`}
                                                strokeDashoffset={r.offset}
                                            />
                                        ))}
                                    </svg>
                                    <div className="absolute inset-0 flex flex-col items-center justify-center">
                                        <span className="text-xl font-bold">{izin.length.toLocaleString(locale)}</span>
                                        <span className="text-xs text-stone-500">{s.izinUnit}</span>
                                    </div>
                                </div>
                                <ul className="min-w-[150px] flex-1 space-y-2 text-sm">
                                    {ruasDonut.map((r) => (
                                        <li key={r.label} className="flex items-center gap-2">
                                            <span
                                                className="size-2.5 shrink-0 rounded-full"
                                                style={{ backgroundColor: r.warna }}
                                            />
                                            <span className="flex-1 truncate text-stone-600" title={r.label}>
                                                {r.label}
                                            </span>
                                            <span className="font-semibold">
                                                {Math.round((r.jumlah / izin.length) * 100)}%
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        ) : (
                            <p className="text-sm text-stone-500">{s.belumIzin}</p>
                        )}
                    </Panel>

                    <Panel
                        judul={s.statModul}
                        subjudul={fasilitas ? isi(s.panelModulSub, { nama: fasilitas.nama }) : s.belumFasilitas}
                    >
                        {fasilitas && fasilitas.modul.length > 0 ? (
                            <div className="flex max-h-64 flex-wrap gap-1.5 overflow-y-auto">
                                {fasilitas.modul.map((m) => (
                                    <span
                                        key={m}
                                        className="rounded-full bg-teal-50 px-2.5 py-1 text-xs font-medium text-teal-800 dark:bg-teal-900/40 dark:text-teal-200"
                                    >
                                        {m}
                                    </span>
                                ))}
                            </div>
                        ) : (
                            <p className="text-sm text-stone-500">{s.tidakAdaModulAktif}</p>
                        )}
                    </Panel>
                </div>
            </div>
        </AppLayout>
    );
}
