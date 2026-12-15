import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { isi, kamus, type Bahasa } from '../bahasa';
import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

interface Props {
    name: string;
    email: string;
    username: string | null;
    roles: string[];
    jumlahIzin: number;
    jumlahKategori: number;
    emailTerverifikasi: boolean;
    bergabung: string;
}

const BULAN: Record<Bahasa, string[]> = {
    id: [
        'Januari',
        'Februari',
        'Maret',
        'April',
        'Mei',
        'Juni',
        'Juli',
        'Agustus',
        'September',
        'Oktober',
        'November',
        'Desember',
    ],
    en: [
        'January',
        'February',
        'March',
        'April',
        'May',
        'June',
        'July',
        'August',
        'September',
        'October',
        'November',
        'December',
    ],
};

function formatTanggal(iso: string, bahasa: Bahasa): string {
    const cocok = iso.match(/^(\d{4})-(\d{2})-(\d{2})/);
    if (!cocok) return iso;
    return `${Number(cocok[3])} ${BULAN[bahasa][Number(cocok[2]) - 1] ?? cocok[2]} ${cocok[1]}`;
}

function inisial(nama: string): string {
    return nama
        .split(' ')
        .map((kata) => kata[0])
        .filter(Boolean)
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

function BarisInfo({ ikon, teks }: { ikon: ReactNode; teks: string }) {
    return (
        <span className="flex items-center gap-2">
            <span className="text-stone-400 dark:text-stone-500">{ikon}</span>
            <span className="truncate">{teks}</span>
        </span>
    );
}

function IkonKecil({ children }: { children: ReactNode }) {
    return (
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
            className="inline-flex size-4 shrink-0 items-center justify-center text-base"
            aria-hidden="true"
        >
            {children}
        </svg>
    );
}

export default function Profile({
    name,
    email,
    username,
    roles,
    jumlahIzin,
    jumlahKategori,
    emailTerverifikasi,
    bergabung,
}: Props) {
    const { auth, fasilitas, tampilan } = usePage<SharedProps>().props;
    const bahasa = tampilan.bahasa;
    const s = kamus[bahasa];

    const perKategori = [
        ...auth.permissions.reduce(
            (peta, item) => peta.set(item.split('.')[0], (peta.get(item.split('.')[0]) ?? 0) + 1),
            new Map<string, number>(),
        ),
    ]
        .map(([label, jumlah]) => ({ label, jumlah }))
        .sort((a, b) => b.jumlah - a.jumlah)
        .slice(0, 5);
    const maksKategori = perKategori[0]?.jumlah ?? 1;

    const kartu = [
        { label: s.peranLabel, nilai: String(roles.length), keterangan: roles.join(', ') || s.belumPeran },
        { label: s.statIzin, nilai: String(jumlahIzin), keterangan: isi(s.kategoriIzinCount, { n: jumlahKategori }) },
        {
            label: s.statusEmail,
            nilai: emailTerverifikasi ? s.statusTerverifikasi : s.statusBelum,
            keterangan: email,
        },
        { label: s.bergabungSejak, nilai: formatTanggal(bergabung, bahasa), keterangan: s.tanggalPembuatanAkun },
    ];

    const detail: { label: string; nilai: string }[] = [
        { label: s.namaLengkap, nilai: name },
        { label: s.namaPengguna, nilai: username ?? '—' },
        { label: s.email, nilai: email },
        { label: s.peranLabel, nilai: roles.join(', ') || '—' },
        { label: s.bergabungSejak, nilai: formatTanggal(bergabung, bahasa) },
        { label: s.statusEmail, nilai: emailTerverifikasi ? s.statusTerverifikasi : s.statusBelum },
    ];

    return (
        <AppLayout>
            <h1 className="mt-2 text-2xl font-bold">{s.profil}</h1>
            <p className="mt-1 text-sm text-stone-500">{s.profilSubjudul}</p>

            <section className="mt-6 overflow-hidden rounded-xl border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="h-28 bg-gradient-to-r from-blue-700 via-cyan-600 to-teal-500" />
                <div className="px-5 pb-5">
                    <div className="flex flex-wrap items-end gap-4">
                        <span className="-mt-10 flex size-20 shrink-0 items-center justify-center rounded-full bg-teal-700 text-2xl font-bold text-white ring-4 ring-white dark:ring-stone-900">
                            {inisial(name)}
                        </span>
                        <div className="min-w-0 pb-1">
                            <div className="flex flex-wrap items-center gap-2">
                                <h2 className="text-xl font-bold">{name}</h2>
                                {roles[0] ? (
                                    <span className="rounded-md bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-800 dark:bg-teal-900/40 dark:text-teal-200">
                                        {roles[0]}
                                    </span>
                                ) : null}
                            </div>
                            <p className="mt-0.5 text-sm text-stone-500">
                                {fasilitas ? `${fasilitas.nama} · ${fasilitas.jenis_label}` : s.profilPenggunaFallback}
                            </p>
                        </div>
                    </div>
                    <div className="mt-4 flex flex-wrap gap-x-6 gap-y-2 border-t border-stone-100 pt-4 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                        <BarisInfo
                            ikon={
                                <IkonKecil>
                                    <rect x="2" y="4" width="20" height="16" rx="2" />
                                    <path d="m22 7-10 6L2 7" />
                                </IkonKecil>
                            }
                            teks={email}
                        />
                        <BarisInfo
                            ikon={
                                <IkonKecil>
                                    <circle cx="12" cy="8" r="4" />
                                    <path d="M4 21c0-4 3.6-6 8-6s8 2 8 6" />
                                </IkonKecil>
                            }
                            teks={username ? `@${username}` : s.tanpaNamaPengguna}
                        />
                        <BarisInfo
                            ikon={
                                <IkonKecil>
                                    <path d="M12 22s8-3.6 8-10V5l-8-3-8 3v7c0 6.4 8 10 8 10Z" />
                                    <path d="m9 12 2 2 4-4" />
                                </IkonKecil>
                            }
                            teks={roles.join(', ') || s.tanpaPeran}
                        />
                        <BarisInfo
                            ikon={
                                <IkonKecil>
                                    <rect x="3" y="4" width="18" height="18" rx="2" />
                                    <path d="M16 2v4M8 2v4M3 10h18" />
                                </IkonKecil>
                            }
                            teks={isi(s.bergabungLabel, { tanggal: formatTanggal(bergabung, bahasa) })}
                        />
                    </div>
                </div>
            </section>

            <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                {kartu.map((k) => (
                    <div
                        key={k.label}
                        className="rounded-xl border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900"
                    >
                        <p className="text-sm text-stone-500">{k.label}</p>
                        <p className="mt-1 truncate text-xl font-bold" title={k.nilai}>
                            {k.nilai}
                        </p>
                        <p className="mt-1 line-clamp-1 text-xs text-stone-500" title={k.keterangan}>
                            {k.keterangan}
                        </p>
                    </div>
                ))}
            </div>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-3">
                <section className="rounded-xl border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900 lg:col-span-2">
                    <h2 className="font-semibold">{s.tentang}</h2>
                    <p className="mt-3 text-sm leading-relaxed text-stone-600 dark:text-stone-300">
                        {isi(s.tentangAwal, { nama: name, email })}
                        {fasilitas ? isi(s.padaFasilitas, { nama: fasilitas.nama }) : ''}
                        {isi(s.denganPeran, { peran: roles.join(', ') || s.tanpaPeran })}{' '}
                        {isi(s.aksesKalimat, { jumlah: jumlahIzin, kategori: jumlahKategori })}
                    </p>
                    <div className="mt-5 grid gap-x-8 gap-y-4 border-t border-stone-100 pt-5 sm:grid-cols-2 dark:border-stone-800">
                        {detail.map((d) => (
                            <div key={d.label}>
                                <p className="text-xs text-stone-400">{d.label}</p>
                                <p className="mt-1 truncate text-sm font-medium" title={d.nilai}>
                                    {d.nilai}
                                </p>
                            </div>
                        ))}
                    </div>
                </section>

                <section className="rounded-xl border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.panelIzinKategori}</h2>
                    <p className="mt-0.5 text-sm text-stone-500">{s.aksesTerbanyakSub}</p>
                    <div className="mt-4 space-y-4">
                        {perKategori.length > 0 ? (
                            perKategori.map((k) => (
                                <div key={k.label}>
                                    <div className="flex items-center justify-between text-sm">
                                        <span className="font-medium">{k.label}</span>
                                        <span className="text-stone-500">
                                            {k.jumlah} {s.izinUnit}
                                        </span>
                                    </div>
                                    <div className="mt-1.5 h-2 overflow-hidden rounded-full bg-stone-100 dark:bg-stone-800">
                                        <div
                                            className="h-full rounded-full bg-gradient-to-r from-blue-700 via-cyan-600 to-teal-500"
                                            style={{ width: `${Math.round((k.jumlah / maksKategori) * 100)}%` }}
                                        />
                                    </div>
                                </div>
                            ))
                        ) : (
                            <p className="text-sm text-stone-500">{s.belumIzin}</p>
                        )}
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
