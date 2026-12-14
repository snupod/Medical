import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { ambilJson, GalatApi } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { Flash, ToastLokal } from '../../../../components/Controls';
import {
    DaftarKunjungan,
    enc,
    kelasAksiKecil,
    TombolPemeriksaan,
    type BarisDaftarUmum,
} from '../../../../components/Pelayanan';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface Props {
    pelayananData: Paged<BarisDaftarUmum>;
    filters: { search: string; per_page: number };
}

export default function SoPerawatDaftar(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);
    const bolehHadir = page.props.auth.permissions.includes('pelayanan.so_perawat');

    const hadir = async (b: BarisDaftarUmum) => {
        try {
            const balasan = await ambilJson<{ success: boolean; message: string }>(
                `/api/pelayanan/hadir/${enc(b.nomor_register)}`,
            );
            setToast({ pesan: balasan.message, jenis: 'sukses', kunci: Date.now() });
            router.reload();
        } catch (e) {
            setToast({
                pesan: e instanceof GalatApi ? e.message : 'Permintaan gagal.',
                jenis: 'galat',
                kunci: Date.now(),
            });
        }
    };

    return (
        <AppLayout>
            <Flash />
            <DaftarKunjungan
                judul={s.soPerawat}
                endpoint="/pelayanan/so-perawat"
                data={props.pelayananData}
                filters={props.filters}
                labelMedis={s.dokter}
                tampilkanStatus
                renderAksi={(b) => (
                    <>
                        {bolehHadir ? (
                            <button type="button" className={kelasAksiKecil} onClick={() => void hadir(b)}>
                                <i className="fa-solid fa-bullhorn" aria-hidden="true" />
                                {s.panggil}
                            </button>
                        ) : null}
                        <TombolPemeriksaan baris={b} dasar="/pelayanan/so-perawat" />
                    </>
                )}
            />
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
