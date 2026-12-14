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

interface ParameterPilihan {
    id: number;
    kode: string;
    nama: string;
    satuan: string | null;
    numerik: boolean;
    aktif: boolean;
    urutan: number;
}

interface GroupLab {
    id: number;
    nama: string;
    items: { id: number; urutan: number; parameter_id: number }[];
}

interface BarisItem {
    nama: string;
    bidang: string;
    sub_bidang: string;
    tarif: string;
    parameter_ids: ReadonlySet<number>;
}

interface Props {
    pendaftarans: PendaftaranPilihan[];
    parameters: ParameterPilihan[];
    group_lab: GroupLab[];
}

const itemKosong = (): BarisItem => ({
    nama: '',
    bidang: '',
    sub_bidang: '',
    tarif: '',
    parameter_ids: new Set(),
});

export default function LaboratoriumCreate(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [pendaftaranId, setPendaftaranId] = useState('');
    const [cito, setCito] = useState(false);
    const [icd10, setIcd10] = useState('');
    const [catatan, setCatatan] = useState('');
    const [items, setItems] = useState<BarisItem[]>([itemKosong()]);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const ubahItem = (i: number, kunci: keyof BarisItem, v: string | ReadonlySet<number>) =>
        setItems((lama) => lama.map((b, j) => (j === i ? { ...b, [kunci]: v } : b)));

    const alihParameter = (i: number, id: number, v: boolean) =>
        setItems((lama) =>
            lama.map((b, j) => {
                if (j !== i) return b;
                const baru = new Set(b.parameter_ids);
                if (v) baru.add(id);
                else baru.delete(id);
                return { ...b, parameter_ids: baru };
            }),
        );

    const simpan = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/pelayanan-penunjang/laboratorium',
            {
                pendaftaran_id: Number(pendaftaranId),
                cito,
                icd10: icd10 || null,
                catatan: catatan || null,
                items: items
                    .filter((b) => b.nama.trim())
                    .map((b) => ({
                        nama: b.nama,
                        bidang: b.bidang || null,
                        sub_bidang: b.sub_bidang || null,
                        tarif: b.tarif === '' ? null : Number(b.tarif),
                        parameter_ids: [...b.parameter_ids],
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
                    {s.orderBaru} — {s.laboratorium}
                </h1>
                <Flash />
                {galatAtas ? (
                    <p className="rounded-lg bg-red-50 px-4 py-3 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-200">
                        {galatAtas}
                    </p>
                ) : null}
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2">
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
                        <Field label={s.icd10} error={galat.icd10}>
                            <input
                                value={icd10}
                                onChange={(e) => setIcd10(e.target.value)}
                                maxLength={20}
                                className={inputCls}
                            />
                        </Field>
                        <label className="flex items-center gap-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                            <input
                                type="checkbox"
                                checked={cito}
                                onChange={(e) => setCito(e.target.checked)}
                                className="size-4 accent-teal-700"
                            />
                            {s.cito}
                        </label>
                        <Field label={s.catatan} error={galat.catatan}>
                            <input
                                value={catatan}
                                onChange={(e) => setCatatan(e.target.value)}
                                maxLength={2000}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                </section>

                {props.group_lab.length > 0 ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="mb-2 text-sm font-semibold">{s.groupLab}</h2>
                        <div className="flex flex-wrap gap-2">
                            {props.group_lab.map((g) => (
                                <button
                                    key={g.id}
                                    type="button"
                                    className={btnSecondary}
                                    onClick={() =>
                                        setItems((lama) => [
                                            ...lama,
                                            {
                                                ...itemKosong(),
                                                nama: g.nama,
                                                parameter_ids: new Set(g.items.map((i) => i.parameter_id)),
                                            },
                                        ])
                                    }
                                >
                                    <i className="fa-solid fa-plus" aria-hidden="true" />
                                    {g.nama}
                                </button>
                            ))}
                        </div>
                    </section>
                ) : null}

                {items.map((b, i) => (
                    <section
                        key={i}
                        className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900"
                    >
                        <div className="mb-3 flex items-center justify-between">
                            <h2 className="text-sm font-semibold">
                                {s.parameter} {i + 1}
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
                            <Field label={`${s.nama} *`}>
                                <input
                                    value={b.nama}
                                    onChange={(e) => ubahItem(i, 'nama', e.target.value)}
                                    required
                                    maxLength={150}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.bidang}>
                                <input
                                    value={b.bidang}
                                    onChange={(e) => ubahItem(i, 'bidang', e.target.value)}
                                    maxLength={150}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.subBidang}>
                                <input
                                    value={b.sub_bidang}
                                    onChange={(e) => ubahItem(i, 'sub_bidang', e.target.value)}
                                    maxLength={150}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.tarif}>
                                <input
                                    value={b.tarif}
                                    onChange={(e) => ubahItem(i, 'tarif', e.target.value)}
                                    type="number"
                                    min={0}
                                    step="any"
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        {props.parameters.length > 0 ? (
                            <div className="mt-3">
                                <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                    {s.parameter}
                                </span>
                                <div className="grid max-h-48 gap-1.5 overflow-y-auto sm:grid-cols-2 lg:grid-cols-3">
                                    {props.parameters.map((p) => (
                                        <label
                                            key={p.id}
                                            className="flex cursor-pointer items-center gap-2 text-sm text-stone-700 dark:text-stone-200"
                                        >
                                            <input
                                                type="checkbox"
                                                checked={b.parameter_ids.has(p.id)}
                                                onChange={(e) => alihParameter(i, p.id, e.target.checked)}
                                                className="size-4 shrink-0 accent-teal-700"
                                            />
                                            {p.kode} — {p.nama}
                                        </label>
                                    ))}
                                </div>
                            </div>
                        ) : null}
                    </section>
                ))}

                <div className="flex items-center justify-end gap-2">
                    <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim || !pendaftaranId}>
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
        </AppLayout>
    );
}
