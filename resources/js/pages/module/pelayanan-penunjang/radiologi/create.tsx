import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface PendaftaranPilihan {
    id: number;
    nomor_register: string;
    tanggal_kujungan: string;
    pasien: { id: number; nama: string; no_rm: string } | null;
}

interface Props {
    pendaftarans: PendaftaranPilihan[];
    dokters: { id: number; nama: string }[];
    radiologiJenis: { id: number; nama: string }[];
    radiologiPemeriksaans: { id: number; nama: string; id_jenis: number }[];
}

interface BarisItem {
    nama_pemeriksaan: string;
    pemeriksaan_id: number | null;
    jenis_id: number | null;
    ruang_id: string;
    tarif: string;
}

const itemKosong = (): BarisItem => ({
    nama_pemeriksaan: '',
    pemeriksaan_id: null,
    jenis_id: null,
    ruang_id: '',
    tarif: '',
});

export default function RadiologiCreate(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [pendaftaranId, setPendaftaranId] = useState('');
    const [dokterId, setDokterId] = useState('');
    const [modality, setModality] = useState('');
    const [prioritas, setPrioritas] = useState('rutin');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [hamil, setHamil] = useState(false);
    const [berat, setBerat] = useState('');
    const [catatan, setCatatan] = useState('');
    const [items, setItems] = useState<BarisItem[]>([itemKosong()]);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const pendaftaranTerpilih = props.pendaftarans.find((p) => String(p.id) === pendaftaranId);

    const simpan = () => {
        if (!pendaftaranTerpilih?.pasien) return;
        setMengirim(true);
        setGalat({});
        router.post(
            '/pelayanan-penunjang/radiologi',
            {
                pendaftaran_id: Number(pendaftaranId),
                pasien_id: pendaftaranTerpilih.pasien.id,
                dokter_id: dokterId ? Number(dokterId) : null,
                modality: modality || null,
                prioritas,
                tanggal,
                hamil,
                berat_badan_kg: berat === '' ? null : Number(berat),
                catatan: catatan || null,
                items: items
                    .filter((b) => b.nama_pemeriksaan.trim())
                    .map((b) => ({
                        nama_pemeriksaan: b.nama_pemeriksaan,
                        pemeriksaan_id: b.pemeriksaan_id,
                        jenis_id: b.jenis_id,
                        ruang_id: b.ruang_id || null,
                        tarif: b.tarif === '' ? null : Number(b.tarif),
                    })),
            },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const galatAtas = Object.entries(galat)
        .map(([k, v]) => `${k}: ${v}`)
        .join(' · ');

    return (
        <AppLayout>
            <div className="space-y-4">
                <h1 className="mt-2 text-2xl font-bold">
                    {s.orderBaru} — {s.radiologi}
                </h1>
                <Flash />
                {galatAtas ? (
                    <p className="rounded-lg bg-red-50 px-4 py-3 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-200">
                        {galatAtas}
                    </p>
                ) : null}
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Field label={s.pendaftaran} error={galat.pendaftaran_id}>
                            <select
                                value={pendaftaranId}
                                onChange={(e) => setPendaftaranId(e.target.value)}
                                required
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {props.pendaftarans.map((p) => (
                                    <option key={p.id} value={p.id}>
                                        {p.nomor_register} — {p.pasien?.nama ?? '—'} ({p.tanggal_kujungan.slice(0, 10)})
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.dokter} error={galat.dokter_id}>
                            <select value={dokterId} onChange={(e) => setDokterId(e.target.value)} className={inputCls}>
                                <option value="">{s.pilih}</option>
                                {props.dokters.map((d) => (
                                    <option key={d.id} value={d.id}>
                                        {d.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.modality} error={galat.modality}>
                            <input
                                value={modality}
                                onChange={(e) => setModality(e.target.value)}
                                maxLength={20}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.priority} error={galat.prioritas}>
                            <select
                                value={prioritas}
                                onChange={(e) => setPrioritas(e.target.value)}
                                className={inputCls}
                            >
                                {['rutin', 'segera', 'darurat'].map((p) => (
                                    <option key={p} value={p}>
                                        {p}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.tanggal} error={galat.tanggal}>
                            <input
                                type="date"
                                value={tanggal}
                                onChange={(e) => setTanggal(e.target.value)}
                                required
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.beratBadan} error={galat.berat_badan_kg}>
                            <input
                                type="number"
                                min={1}
                                max={400}
                                value={berat}
                                onChange={(e) => setBerat(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <label className="flex items-center gap-2 self-end pb-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                            <input
                                type="checkbox"
                                checked={hamil}
                                onChange={(e) => setHamil(e.target.checked)}
                                className="size-4 accent-teal-700"
                            />
                            {s.hamil}
                        </label>
                        <div className="sm:col-span-2">
                            <Field label={s.catatan} error={galat.catatan}>
                                <input
                                    value={catatan}
                                    onChange={(e) => setCatatan(e.target.value)}
                                    maxLength={2000}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                    </div>
                </section>

                {items.map((b, i) => (
                    <section
                        key={i}
                        className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900"
                    >
                        <div className="mb-3 flex items-center justify-between">
                            <h2 className="text-sm font-semibold">
                                {s.radiologi} {i + 1}
                            </h2>
                            <div className="flex gap-2">
                                <button
                                    type="button"
                                    className={`${btnSecondary} px-2.5 py-1.5 text-xs`}
                                    onClick={() => setItems((lama) => [...lama, itemKosong()])}
                                >
                                    <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahItem}
                                </button>
                                {items.length > 1 ? (
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center gap-2 rounded-md border border-red-300 bg-white px-3 py-1.5 text-xs font-medium text-red-700 shadow-sm hover:bg-red-50 dark:border-red-900 dark:bg-stone-800"
                                        aria-label={s.hapus}
                                        onClick={() => setItems((lama) => lama.filter((_, j) => j !== i))}
                                    >
                                        <i className="fa-solid fa-trash" aria-hidden="true" />
                                    </button>
                                ) : null}
                            </div>
                        </div>
                        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                            <Field label={`${s.namaPemeriksaan} *`}>
                                <select
                                    value={b.pemeriksaan_id == null ? '' : String(b.pemeriksaan_id)}
                                    onChange={(e) => {
                                        const id = e.target.value === '' ? null : Number(e.target.value);
                                        const terpilih = props.radiologiPemeriksaans.find((p) => p.id === id);
                                        setItems((lama) =>
                                            lama.map((x, j) =>
                                                j === i
                                                    ? {
                                                          ...x,
                                                          pemeriksaan_id: id,
                                                          jenis_id: terpilih?.id_jenis ?? null,
                                                          nama_pemeriksaan: terpilih?.nama ?? '',
                                                      }
                                                    : x,
                                            ),
                                        );
                                    }}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {props.radiologiPemeriksaans.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.jenis}>
                                <select
                                    value={b.jenis_id == null ? '' : String(b.jenis_id)}
                                    onChange={(e) =>
                                        setItems((lama) =>
                                            lama.map((x, j) =>
                                                j === i
                                                    ? {
                                                          ...x,
                                                          jenis_id:
                                                              e.target.value === '' ? null : Number(e.target.value),
                                                      }
                                                    : x,
                                            ),
                                        )
                                    }
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {props.radiologiJenis.map((j) => (
                                        <option key={j.id} value={j.id}>
                                            {j.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.ruang}>
                                <input
                                    value={b.ruang_id}
                                    onChange={(e) =>
                                        setItems((lama) =>
                                            lama.map((x, j) => (j === i ? { ...x, ruang_id: e.target.value } : x)),
                                        )
                                    }
                                    maxLength={60}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.tarif}>
                                <input
                                    type="number"
                                    min={0}
                                    step="any"
                                    value={b.tarif}
                                    onChange={(e) =>
                                        setItems((lama) =>
                                            lama.map((x, j) => (j === i ? { ...x, tarif: e.target.value } : x)),
                                        )
                                    }
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                    </section>
                ))}

                <div className="flex items-center justify-end gap-2">
                    <button
                        type="button"
                        className={btnPrimary}
                        onClick={simpan}
                        disabled={mengirim || !pendaftaranTerpilih?.pasien}
                    >
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
        </AppLayout>
    );
}
