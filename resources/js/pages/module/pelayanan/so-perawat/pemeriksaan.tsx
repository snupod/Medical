import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../../components/Controls';
import { PanelTriase } from '../../../../components/PanelDomain';
import {
    enc,
    FormTandaVital,
    KartuPasien,
    nilaiVitalDari,
    type AlergiOpsi,
    type DataPasienUmum,
    type GcsOpsi,
} from '../../../../components/Pelayanan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

type BarisRecord = Record<string, unknown>;

interface Props {
    pelayanan: DataPasienUmum;
    so_perawat: BarisRecord | null;
    norawat: string;
    mode: string | null;
    gcs_eye: GcsOpsi[];
    gcs_verbal: GcsOpsi[];
    gcs_motorik: GcsOpsi[];
    gcs_kesadaran: GcsOpsi[];
    alergi_data: AlergiOpsi[];
    pendaftaran_id: number | null;
}

export default function SoPerawatPemeriksaan(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const ubahMode = props.so_perawat !== null;
    const [vital, setVital] = useState<Record<string, string>>(() => nilaiVitalDari(props.so_perawat));
    const [catatan, setCatatan] = useState(() => {
        const sn = props.so_perawat?.summernote;
        return sn == null ? '' : typeof sn === 'string' ? sn : JSON.stringify(sn);
    });
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const simpan = () => {
        setMengirim(true);
        setGalat({});
        const payload = {
            no_rawat: props.norawat,
            nomor_rm: props.pelayanan.nomor_rm,
            nama: props.pelayanan.nama,
            seks: props.pelayanan.jenis_kelamin || null,
            penjamin: props.pelayanan.penjamin || null,
            tanggal_lahir: props.pelayanan.tanggal_lahir || null,
            umur: props.pelayanan.umur || null,
            sistol: vital.sistol || null,
            distol: vital.distol || null,
            tensi: vital.tensi || null,
            suhu: vital.suhu || null,
            nadi: vital.nadi || null,
            rr: vital.rr || null,
            tinggi: vital.tinggi || null,
            berat: vital.berat || null,
            spo2: vital.spo2 || null,
            lingkar_perut: vital.lingkar_perut || null,
            nilai_bmi: vital.nilai_bmi || null,
            status_bmi: vital.status_bmi || null,
            jenis_alergi: vital.jenis_alergi || null,
            alergi: vital.alergi || null,
            eye: vital.eye === '' ? null : Number(vital.eye),
            verbal: vital.verbal === '' ? null : Number(vital.verbal),
            motorik: vital.motorik === '' ? null : Number(vital.motorik),
            kesadaran: vital.kesadaran || null,
            summernote: catatan || null,
        };
        const opsi = {
            preserveScroll: true,
            onError: (e: Record<string, string>) => setGalat(e),
            onFinish: () => setMengirim(false),
        };
        if (ubahMode) {
            router.put(`/pelayanan/so-perawat/${enc(props.norawat)}`, payload, opsi);
        } else {
            router.post('/pelayanan/so-perawat', payload, opsi);
        }
    };

    return (
        <AppLayout>
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.pemeriksaanPerawat}</h1>
                </div>
                <Flash />
                <KartuPasien pelayanan={props.pelayanan} />
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="mb-3 text-sm font-semibold">{s.tandaVital}</h2>
                    <FormTandaVital
                        nilai={vital}
                        ubah={(k, v) => setVital((lama) => ({ ...lama, [k]: v }))}
                        galat={galat}
                        gcsEye={props.gcs_eye}
                        gcsVerbal={props.gcs_verbal}
                        gcsMotorik={props.gcs_motorik}
                        gcsKesadaran={props.gcs_kesadaran}
                        alergiData={props.alergi_data}
                    />
                    <div className="mt-4">
                        <Field label={s.catatanPemeriksaan} error={galat.summernote}>
                            <textarea
                                value={catatan}
                                onChange={(e) => setCatatan(e.target.value)}
                                rows={4}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                </section>
                <PanelTriase pendaftaranId={props.pendaftaran_id} />
                <div className="flex items-center justify-end">
                    <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
        </AppLayout>
    );
}
