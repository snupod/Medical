import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { ambilJson, GalatApi, kirimJson } from '../../../../api';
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

export default function SoapBidanDaftar(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);
    const bolehSelesai = page.props.auth.permissions.includes('pelayanan.soap_bidan');

    const kabar = (e: unknown) =>
        setToast({
            pesan: e instanceof GalatApi ? e.message : 'Permintaan gagal.',
            jenis: 'galat',
            kunci: Date.now(),
        });

    const panggil = async (b: BarisDaftarUmum) => {
        try {
            const balasan = await ambilJson<{ success: boolean; message: string }>(
                `/api/pelayanan/hadir-bidan/${enc(b.nomor_register)}`,
            );
            setToast({ pesan: balasan.message, jenis: 'sukses', kunci: Date.now() });
            router.reload();
        } catch (e) {
            kabar(e);
        }
    };

    const selesai = async (b: BarisDaftarUmum) => {
        try {
            const balasan = await kirimJson<{ success: boolean; message: string }>(
                `/api/pelayanan/selesai-bidan/${enc(b.nomor_register)}`,
                {},
            );
            setToast({ pesan: balasan.message, jenis: 'sukses', kunci: Date.now() });
            router.reload();
        } catch (e) {
            kabar(e);
        }
    };

    return (
        <AppLayout>
            <Flash />
            <DaftarKunjungan
                judul={s.soapBidan}
                endpoint="/pelayanan/soap-bidan"
                data={props.pelayananData}
                filters={props.filters}
                labelMedis={s.bidan}
                tampilkanStatus
                renderAksi={(b) => (
                    <>
                        {b.can_call ? (
                            <button type="button" className={kelasAksiKecil} onClick={() => void panggil(b)}>
                                <i className="fa-solid fa-bullhorn" aria-hidden="true" />
                                {s.panggil}
                            </button>
                        ) : null}
                        <TombolPemeriksaan baris={b} dasar="/pelayanan/soap-bidan" />
                        <Link
                            href={`/pelayanan/soap-bidan/permintaan/${enc(b.nomor_register)}`}
                            className={kelasAksiKecil}
                        >
                            <i className="fa-solid fa-file-medical" aria-hidden="true" />
                            {s.permintaan}
                        </Link>
                        <Link
                            href={`/pelayanan/soap-bidan/rujukan/${enc(b.nomor_register)}`}
                            className={kelasAksiKecil}
                        >
                            <i className="fa-solid fa-bed-pulse" aria-hidden="true" />
                            {s.rujukan}
                        </Link>
                        <Link
                            href={`/pelayanan/soap-bidan/konfirmasi/${enc(b.nomor_register)}`}
                            className={kelasAksiKecil}
                        >
                            <i className="fa-solid fa-paperclip" aria-hidden="true" />
                            {s.berkasKonfirmasi}
                        </Link>
                        {bolehSelesai ? (
                            <button type="button" className={kelasAksiKecil} onClick={() => void selesai(b)}>
                                <i className="fa-solid fa-check" aria-hidden="true" />
                                {s.selesaiKunjungan}
                            </button>
                        ) : null}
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
