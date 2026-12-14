import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../../components/Controls';
import { enc, KartuPasien, type DataPasienUmum } from '../../../../components/Pelayanan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

type BarisRecord = Record<string, unknown>;

interface SpesialisOpsi {
    id: number;
    nama: string;
    kode: string;
}

interface SubspesialisOpsi {
    id: number;
    nama: string;
    kode: string;
    kode_rujukan: string;
    id_spesialis: number;
}

interface Props {
    pelayanan: DataPasienUmum;
    spesialis: SpesialisOpsi[];
    subspesialis: SubspesialisOpsi[];
    sarana: { kode: string; nama: string }[];
    existingRujukan: { rujukan: BarisRecord; detail: BarisRecord | null } | null;
}

function teks(v: unknown): string {
    return v == null
        ? ''
        : typeof v === 'string'
          ? v
          : typeof v === 'number' || typeof v === 'boolean'
            ? String(v)
            : JSON.stringify(v);
}

export default function Rujukan(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const jenis = page.url.startsWith('/pelayanan/soap-bidan') ? 'bidan' : 'dokter';
    const norawat = props.pelayanan.nomor_register;

    const lama = props.existingRujukan;
    const detail = lama?.detail ?? null;
    const rujukan = lama?.rujukan ?? null;
    const revisi = lama !== null;

    const [nilai, setNilai] = useState<Record<string, string>>(() => ({
        penjamin: teks(detail?.penjamin ?? rujukan?.penjamin) || 'UMUM',
        tanggal_rujukan: teks(detail?.tanggal_rujukan ?? rujukan?.tanggal_rujukan).slice(0, 10),
        tujuan_rujukan: teks(detail?.tujuan_rujukan),
        opsi_rujukan: teks(detail?.opsi_rujukan) || '1',
        sarana: teks(detail?.sarana),
        kategori_rujukan: teks(detail?.kategori_rujukan),
        alasan_tacc: teks(detail?.alasan_tacc),
        spesialis: teks(detail?.spesialis_kode),
        sub_spesialis: teks(detail?.sub_spesialis),
        tujuan_rujukan_spesialis: teks(detail?.tujuan_rujukan_spesialis),
    }));
    const [jenisRujukan] = useState(() => teks(detail?.jenis_rujukan ?? rujukan?.jenis_rujukan) || 'sakit');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const ubah = (kunci: string, v: string) => setNilai((lamaNilai) => ({ ...lamaNilai, [kunci]: v }));

    const spesialisTerpilih = props.spesialis.find((sp) => sp.kode === nilai.spesialis);
    const subTerpilih = spesialisTerpilih
        ? props.subspesialis.filter((sub) => sub.id_spesialis === spesialisTerpilih.id)
        : props.subspesialis;

    const simpan = () => {
        setMengirim(true);
        setGalat({});
        const opsi = {
            preserveScroll: true,
            onError: (e: Record<string, string>) => setGalat(e),
            onFinish: () => setMengirim(false),
        };
        if (revisi) {
            router.put(
                `/pelayanan/soap-${jenis}/rujukan/${enc(norawat)}`,
                { jenis_rujukan: jenisRujukan, ...nilai },
                opsi,
            );
        } else {
            router.post(
                `/pelayanan/soap-${jenis}/rujukan`,
                {
                    ...nilai,
                    no_rawat: norawat,
                    nomor_rm: props.pelayanan.nomor_rm,
                },
                opsi,
            );
        }
    };

    const input = (kunci: string, label: string, propsInput: React.InputHTMLAttributes<HTMLInputElement> = {}) => (
        <Field label={label} error={galat[kunci]}>
            <input
                value={nilai[kunci] ?? ''}
                onChange={(e) => ubah(kunci, e.target.value)}
                className={inputCls}
                {...propsInput}
            />
        </Field>
    );

    return (
        <AppLayout>
            <div className="space-y-4">
                <h1 className="mt-2 text-2xl font-bold">{s.rujukan}</h1>
                <Flash />
                <KartuPasien pelayanan={props.pelayanan} />
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={s.penjamin} error={galat.penjamin}>
                            <select
                                value={nilai.penjamin}
                                onChange={(e) => ubah('penjamin', e.target.value)}
                                className={inputCls}
                            >
                                {['BPJS', 'JKN', 'UMUM'].map((p) => (
                                    <option key={p} value={p}>
                                        {p}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        {input('tanggal_rujukan', s.tanggal, { type: 'date' })}
                        {input('tujuan_rujukan', s.tujuan, { required: true })}
                        <Field label={s.opsiRujukan} error={galat.opsi_rujukan}>
                            <select
                                value={nilai.opsi_rujukan}
                                onChange={(e) => ubah('opsi_rujukan', e.target.value)}
                                className={inputCls}
                            >
                                <option value="1">1</option>
                                <option value="2">2</option>
                            </select>
                        </Field>
                        <Field label={s.sarana} error={galat.sarana}>
                            <select
                                value={nilai.sarana}
                                onChange={(e) => ubah('sarana', e.target.value)}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {props.sarana.map((sr) => (
                                    <option key={sr.kode} value={sr.kode}>
                                        {sr.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        {input('kategori_rujukan', s.kategori)}
                        {input('alasan_tacc', s.alasanTacc)}
                        <Field label={s.spesialisLabel} error={galat.spesialis}>
                            <select
                                value={nilai.spesialis}
                                onChange={(e) => {
                                    ubah('spesialis', e.target.value);
                                    ubah('sub_spesialis', '');
                                }}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {props.spesialis.map((sp) => (
                                    <option key={sp.id} value={sp.kode}>
                                        {sp.kode} — {sp.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.subspesialis} error={galat.sub_spesialis}>
                            <select
                                value={nilai.sub_spesialis}
                                onChange={(e) => ubah('sub_spesialis', e.target.value)}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {subTerpilih.map((sub) => (
                                    <option key={sub.id} value={sub.kode}>
                                        {sub.kode} — {sub.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        {input('tujuan_rujukan_spesialis', `${s.tujuan} ${s.subspesialis}`)}
                    </div>
                    <div className="mt-4 flex items-center justify-end">
                        <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                            {mengirim ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
