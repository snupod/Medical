import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { ambilJson, GalatApi } from '../../../api';
import { kamus } from '../../../bahasa';
import { Flash, ModalHapus, ToastLokal } from '../../../components/Controls';
import { DaftarKunjungan, enc, kelasAksiKecil, type BarisDaftarUmum } from '../../../components/Pelayanan';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface Props {
    pelayananData: Paged<BarisDaftarUmum>;
    filters: { search: string; per_page: number };
}

interface EntriLinimasa {
    created_at?: string;
    description?: string;
    keterangan?: string;
    catatan?: string;
}

export default function DasborPelayanan(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const [batalBaris, setBatalBaris] = useState<BarisDaftarUmum | null>(null);
    const [linimasa, setLinimasa] = useState<{ rm: string; entri: EntriLinimasa[] } | null>(null);
    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);
    const bolehBatal = page.props.auth.permissions.includes('pelayanan.kunjungan_batal_final');

    const kabar = (pesan: string, jenis: 'sukses' | 'galat' = 'sukses') =>
        setToast({ pesan, jenis, kunci: Date.now() });

    const panggil = async (b: BarisDaftarUmum) => {
        try {
            const balasan = await ambilJson<{ success: boolean; message: string }>(
                `/api/pelayanan/hadir-dokter/${enc(b.nomor_register)}`,
            );
            kabar(balasan.message);
            router.reload();
        } catch (e) {
            kabar(e instanceof GalatApi ? e.message : 'Permintaan gagal.', 'galat');
        }
    };

    const muatLinimasa = async (b: BarisDaftarUmum) => {
        try {
            const balasan = await ambilJson<{ success: boolean; entries: EntriLinimasa[] }>(
                `/api/pelayanan/cppt/timeline/${encodeURIComponent(b.nomor_rm)}`,
            );
            setLinimasa({ rm: b.nomor_rm, entri: balasan.entries ?? [] });
        } catch (e) {
            kabar(e instanceof GalatApi ? e.message : 'Permintaan gagal.', 'galat');
        }
    };

    return (
        <AppLayout>
            <Flash />
            <DaftarKunjungan
                judul={s.dasborPelayanan}
                endpoint="/pelayanan"
                data={props.pelayananData}
                filters={props.filters}
                labelMedis={s.dokter}
                renderAksi={(b) => (
                    <>
                        <button type="button" className={kelasAksiKecil} onClick={() => void panggil(b)}>
                            <i className="fa-solid fa-bullhorn" aria-hidden="true" />
                            {s.panggil}
                        </button>
                        <button type="button" className={kelasAksiKecil} onClick={() => void muatLinimasa(b)}>
                            <i className="fa-solid fa-clock-rotate-left" aria-hidden="true" />
                            {s.riwayat}
                        </button>
                        {bolehBatal ? (
                            <button
                                type="button"
                                className="inline-flex items-center gap-1 rounded-md border border-red-300 bg-white px-2 py-1 text-[11px] font-medium text-red-700 shadow-sm hover:bg-red-50 dark:border-red-900 dark:bg-stone-800 dark:hover:bg-red-950/40"
                                onClick={() => setBatalBaris(b)}
                            >
                                <i className="fa-solid fa-trash" aria-hidden="true" />
                                {s.batalSingkat}
                            </button>
                        ) : null}
                    </>
                )}
            />
            {batalBaris ? (
                <ModalHapus
                    judul={s.hapusJudul.replace('{judul}', s.dasborPelayanan)}
                    keterangan={`${s.batalkanKunjungan.replace('{nama}', batalBaris.pasien?.nama ?? batalBaris.nomor_rm)}`}
                    labelBatal={s.batal}
                    labelHapus={s.batalSingkat}
                    terbuka
                    onBatal={() => setBatalBaris(null)}
                    onYa={() =>
                        router.delete(`/pelayanan/api/batal/${enc(batalBaris.nomor_register)}`, {
                            preserveScroll: true,
                            onSuccess: () => {
                                setBatalBaris(null);
                                kabar(s.batalSingkat);
                            },
                        })
                    }
                />
            ) : null}
            {linimasa ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setLinimasa(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={`${s.riwayat} ${linimasa.rm}`}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.riwayat} — {linimasa.rm}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setLinimasa(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="space-y-2 overflow-y-auto px-5 py-4 text-sm">
                            {linimasa.entri.length === 0 ? (
                                <p className="text-stone-500">{s.belumAdaRiwayat}</p>
                            ) : (
                                linimasa.entri.map((entri, i) => (
                                    <div
                                        key={i}
                                        className="border-b border-stone-100 pb-2 last:border-0 dark:border-stone-800"
                                    >
                                        <p className="text-xs text-stone-500">{entri.created_at ?? ''}</p>
                                        <p className="break-words">
                                            {entri.description ?? entri.keterangan ?? entri.catatan ?? ''}
                                        </p>
                                    </div>
                                ))
                            )}
                        </div>
                    </div>
                </div>
            ) : null}
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis={toast.jenis}
                    kunci={toast.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}
        </AppLayout>
    );
}
