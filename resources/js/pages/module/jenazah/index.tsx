import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import CrudLayanan, { teksBaris, type BarisLayanan } from '../../../components/CrudLayanan';
import { btnPrimary, btnSecondary, Field, inputCls } from '../../../components/Controls';
import type { SharedProps } from '../../../types';

interface PasienRingkas {
    id: number;
    nama: string;
    no_rm: string;
}

interface Props {
    daftar: BarisLayanan[];
    filters: { q: string };
    pasiens: PasienRingkas[];
    ruangans: unknown[];
}

export default function Jenazah({ daftar, filters, pasiens }: Props) {
    const page = usePage<SharedProps>();
    const bahasa = page.props.tampilan.bahasa;
    const s = kamus[bahasa];
    const en = bahasa === 'en';

    const [keluarTarget, setKeluarTarget] = useState<BarisLayanan | null>(null);
    const [statusKeluar, setStatusKeluar] = useState('diambil');
    const [galatKeluar, setGalatKeluar] = useState<Record<string, string>>({});
    const [prosesKeluar, setProsesKeluar] = useState(false);

    const daftarDenganPasien = daftar.map((b) => {
        const pasien = b.pasien as { id?: number } | null | undefined;
        return { ...b, pasien_id: pasien?.id ?? null };
    });

    const kirimKeluar = () => {
        if (!keluarTarget || prosesKeluar) return;
        setProsesKeluar(true);
        setGalatKeluar({});
        router.post(
            `/jenazah/${keluarTarget.id}/keluar`,
            { status: statusKeluar },
            {
                preserveScroll: true,
                onError: (err) => setGalatKeluar(err),
                onSuccess: () => setKeluarTarget(null),
                onFinish: () => setProsesKeluar(false),
            },
        );
    };

    return (
        <>
            <CrudLayanan
                judul="Penitipan Jenazah"
                judulEn="Deceased Custody"
                endpoint="/jenazah"
                izinKelola="jenazah.kelola"
                daftar={daftarDenganPasien}
                filters={filters}
                labelBaris={(b) => teksBaris(b.nama) || String(b.id)}
                aksiTambahan={(b) =>
                    b.status === 'dititip' ? (
                        <button
                            type="button"
                            className="rounded-md border border-stone-300 bg-white px-2.5 py-1 text-xs font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            onClick={() => {
                                setStatusKeluar('diambil');
                                setGalatKeluar({});
                                setKeluarTarget(b);
                            }}
                        >
                            {en ? 'Release' : 'Keluar'}
                        </button>
                    ) : null
                }
                fields={[
                    {
                        kunci: 'pasien_id',
                        label: s.pasien,
                        tipe: 'select',
                        kosongLabel: s.tidakDipilih,
                        opsi: () => pasiens.map((p) => ({ nilai: p.id, label: `${p.no_rm} — ${p.nama}` })),
                    },
                    { kunci: 'nama', label: s.nama, tipe: 'teks', wajib: true, maks: 150 },
                    { kunci: 'no_rm', label: s.nomorRm, tipe: 'teks', maks: 20 },
                    {
                        kunci: 'tanggal_masuk',
                        label: s.tglMasuk,
                        tipe: 'tanggal',
                        wajib: true,
                        awal: () => new Date().toISOString().slice(0, 10),
                    },
                    {
                        kunci: 'status',
                        label: s.status,
                        tipe: 'select',
                        opsi: [
                            { nilai: 'dititip', label: en ? 'Deposited' : 'Dititip' },
                            { nilai: 'diambil', label: en ? 'Collected' : 'Diambil' },
                            { nilai: 'dimakamkan', label: en ? 'Buried' : 'Dimakamkan' },
                        ],
                    },
                    {
                        kunci: 'penanggung_jawab',
                        label: 'Penanggung Jawab',
                        labelEn: 'Person in Charge',
                        tipe: 'teks',
                        maks: 150,
                    },
                ]}
                kolom={[
                    { kunci: 'nama', label: s.nama },
                    { kunci: 'no_rm', label: s.nomorRm },
                    { kunci: 'status', label: s.status },
                    {
                        kunci: 'tanggal_masuk',
                        label: s.tglMasuk,
                        format: (b) => teksBaris(b.tanggal_masuk).slice(0, 10),
                    },
                    {
                        kunci: 'tanggal_keluar',
                        label: 'Tanggal Keluar',
                        labelEn: 'Release Date',
                        format: (b) => teksBaris(b.tanggal_keluar).slice(0, 10) || '—',
                    },
                    {
                        kunci: 'penanggung_jawab',
                        label: 'Penanggung Jawab',
                        labelEn: 'Person in Charge',
                    },
                ]}
            />

            {keluarTarget ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setKeluarTarget(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={en ? 'Release Deceased' : 'Jenazah Keluar'}
                        className="flex w-full max-w-sm flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {en ? 'Release Deceased' : 'Jenazah Keluar'} — {teksBaris(keluarTarget.nama)}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setKeluarTarget(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="px-5 py-4">
                            <Field label={s.status} error={galatKeluar.status}>
                                <select
                                    value={statusKeluar}
                                    onChange={(e) => setStatusKeluar(e.target.value)}
                                    required
                                    className={inputCls}
                                >
                                    <option value="diambil">{en ? 'Collected' : 'Diambil'}</option>
                                    <option value="dimakamkan">{en ? 'Buried' : 'Dimakamkan'}</option>
                                </select>
                            </Field>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnPrimary} disabled={prosesKeluar} onClick={kirimKeluar}>
                                {prosesKeluar ? s.menyimpan : s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setKeluarTarget(null)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </>
    );
}
