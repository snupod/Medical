import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { ambilJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../../components/Controls';
import { enc, KartuPasien, type DataPasienUmum } from '../../../../components/Pelayanan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface RadiologiPemeriksaanOpsi {
    id: number;
    nama: string;
    id_jenis: number;
}

interface PermintaanTersaji {
    id: number;
    jenis_permintaan: string;
    judul?: string | null;
    keterangan?: string | null;
    detail_permintaan?: string | null;
    tanggal_permintaan?: string | null;
}

interface Props {
    pelayanan: DataPasienUmum;
    norawat: string;
    radiologiPemeriksaans: RadiologiPemeriksaanOpsi[];
}

const JENIS = ['radiologi', 'laboratorium', 'surat_sakit', 'surat_sehat', 'surat_kematian', 'skdp'];

export default function Permintaan(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [jenis, setJenis] = useState('radiologi');
    const [judul, setJudul] = useState('');
    const [keterangan, setKeterangan] = useState('');
    const [detailTeks, setDetailTeks] = useState('');
    const [terpilih, setTerpilih] = useState<ReadonlySet<number>>(new Set());
    const [daftar, setDaftar] = useState<PermintaanTersaji[]>([]);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const muatDaftar = async () => {
        try {
            const balasan = await ambilJson<{ success: boolean; data: PermintaanTersaji[] }>(
                `/api/pelayanan/cetak-data/${enc(props.norawat)}`,
            );
            setDaftar(balasan.data ?? []);
        } catch {
            setDaftar([]);
        }
    };

    useEffect(() => {
        void muatDaftar();
        // Sekali saat halaman dibuka.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    const simpan = () => {
        const detail =
            jenis === 'radiologi'
                ? {
                      pemeriksaan: props.radiologiPemeriksaans
                          .filter((p) => terpilih.has(p.id))
                          .map((p) => ({ id: p.id, nama: p.nama })),
                  }
                : detailTeks.trim()
                  ? { catatan_detail: detailTeks }
                  : null;
        setMengirim(true);
        setGalat({});
        router.post(
            '/pelayanan/permintaan',
            {
                nomor_register: props.norawat,
                jenis_permintaan: jenis,
                judul: judul || null,
                keterangan: keterangan || null,
                detail_permintaan: detail,
            },
            {
                preserveScroll: true,
                onSuccess: () => void muatDaftar(),
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    return (
        <AppLayout>
            <div className="space-y-4">
                <h1 className="mt-2 text-2xl font-bold">{s.permintaan}</h1>
                <Flash />
                <KartuPasien pelayanan={props.pelayanan} />

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={s.jenis} error={galat.jenis_permintaan}>
                            <select value={jenis} onChange={(e) => setJenis(e.target.value)} className={inputCls}>
                                {JENIS.map((j) => (
                                    <option key={j} value={j}>
                                        {j.replaceAll('_', ' ')}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.judul} error={galat.judul}>
                            <input value={judul} onChange={(e) => setJudul(e.target.value)} className={inputCls} />
                        </Field>
                        <div className="sm:col-span-2">
                            <Field label={s.catatan} error={galat.keterangan}>
                                <textarea
                                    value={keterangan}
                                    onChange={(e) => setKeterangan(e.target.value)}
                                    rows={2}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        {jenis === 'radiologi' ? (
                            <div className="sm:col-span-2">
                                <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                    {s.radiologi}
                                </span>
                                <div className="grid max-h-56 gap-1.5 overflow-y-auto sm:grid-cols-2 lg:grid-cols-3">
                                    {props.radiologiPemeriksaans.map((p) => (
                                        <label
                                            key={p.id}
                                            className="flex cursor-pointer items-center gap-2 text-sm text-stone-700 dark:text-stone-200"
                                        >
                                            <input
                                                type="checkbox"
                                                checked={terpilih.has(p.id)}
                                                onChange={(e) =>
                                                    setTerpilih((lama) => {
                                                        const baru = new Set(lama);
                                                        if (e.target.checked) baru.add(p.id);
                                                        else baru.delete(p.id);
                                                        return baru;
                                                    })
                                                }
                                                className="size-4 shrink-0 accent-teal-700"
                                            />
                                            {p.nama}
                                        </label>
                                    ))}
                                </div>
                            </div>
                        ) : (
                            <div className="sm:col-span-2">
                                <Field label={s.catatan} error={galat.detail_permintaan}>
                                    <textarea
                                        value={detailTeks}
                                        onChange={(e) => setDetailTeks(e.target.value)}
                                        rows={2}
                                        className={inputCls}
                                    />
                                </Field>
                            </div>
                        )}
                    </div>
                    <div className="mt-4 flex items-center justify-end">
                        <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                            {mengirim ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>

                {daftar.length > 0 ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="mb-2 text-sm font-semibold">{s.permintaan}</h2>
                        <ul className="space-y-1.5 text-sm">
                            {daftar.map((d) => (
                                <li key={d.id} className="flex flex-wrap gap-2">
                                    <span className="font-mono text-xs font-semibold uppercase">
                                        {d.jenis_permintaan.replaceAll('_', ' ')}
                                    </span>
                                    <span>{d.judul || d.keterangan || '—'}</span>
                                    <span className="text-xs text-stone-500">
                                        {d.tanggal_permintaan?.slice(0, 10) ?? ''}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    </section>
                ) : null}
            </div>
        </AppLayout>
    );
}
