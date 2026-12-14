import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

type Obat = {
    name: string;
    dosis: string;
    rute: string;
};

interface RekonsiliasiBaris {
    id: number;
    pendaftaran_id: number;
    titik: string;
    daftar: Obat[];
    catatan: string | null;
}

interface TitikOpsi {
    value: string;
    label: string;
}

interface PendaftaranOpsi {
    id: number;
    pasien_id: number;
    nomor_register: string | null;
    pasien: { id: number; nama: string; no_rm: string } | null;
}

interface Props {
    baris: RekonsiliasiBaris[];
    terpilih: RekonsiliasiBaris[];
    titik: TitikOpsi[];
    pendaftarans: PendaftaranOpsi[];
}

const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
const td = 'px-3 py-3';
const wadahTabel =
    'overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900';

export default function Rekonsiliasi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const t = (kunci: string, cadangan: string) => (s as unknown as Record<string, string>)[kunci] ?? cadangan;
    const bolehRekonsiliasi = page.props.auth.permissions.includes('rawat_inap.rekonsiliasi');

    const tampil = props.terpilih.length > 0 ? props.terpilih : props.baris;
    const petaPendaftaran = new Map(props.pendaftarans.map((p) => [p.id, p]));
    const labelTitik = (nilai: string) => props.titik.find((o) => o.value === nilai)?.label ?? nilai;

    const [pilihan, setPilihan] = useState(() => {
        const id = props.terpilih[0]?.pendaftaran_id;
        return id != null ? String(id) : '';
    });
    const [pendaftaranId, setPendaftaranId] = useState('');
    const [titik, setTitik] = useState(props.titik[0]?.value ?? '');
    const [catatan, setCatatan] = useState('');
    const [daftar, setDaftar] = useState<Obat[]>([{ name: '', dosis: '', rute: '' }]);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [memproses, setMemproses] = useState(false);
    const galatTampil: Record<string, string> = { ...page.props.errors, ...galat };

    const ubahFilter = (nilai: string) => {
        setPilihan(nilai);
        router.get('/rawat-inap/rekonsiliasi', nilai ? { pendaftaran_id: Number(nilai) } : {}, {
            preserveScroll: true,
            preserveState: true,
        });
    };

    const ubahBaris = (i: number, kunci: keyof Obat, nilai: string) =>
        setDaftar((lama) => lama.map((b, idx) => (idx === i ? { ...b, [kunci]: nilai } : b)));

    const tambahBaris = () => setDaftar((lama) => [...lama, { name: '', dosis: '', rute: '' }]);
    const hapusBaris = (i: number) => setDaftar((lama) => lama.filter((_, idx) => idx !== i));

    const kirim = () => {
        const data: { pendaftaran_id: number; titik: string; daftar: Obat[]; catatan?: string } = {
            pendaftaran_id: Number(pendaftaranId),
            titik,
            daftar: daftar.map((b) => ({ name: b.name.trim(), dosis: b.dosis.trim(), rute: b.rute.trim() })),
            catatan: catatan.trim() ? catatan.trim() : undefined,
        };
        setMemproses(true);
        setGalat({});
        router.post('/rawat-inap/rekonsiliasi', data, {
            preserveScroll: true,
            onError: (e) => setGalat(e),
            onSuccess: () => {
                setDaftar([{ name: '', dosis: '', rute: '' }]);
                setCatatan('');
            },
            onFinish: () => setMemproses(false),
        });
    };

    const opsiPendaftaran = (p: PendaftaranOpsi) =>
        `${p.nomor_register ?? `#${p.id}`}${p.pasien ? ` — ${p.pasien.nama} (${p.pasien.no_rm})` : ''}`;

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{t('rekonsiliasiObat', 'Rekonsiliasi Obat')}</h1>

            <section className="mt-4 max-w-md">
                <Field label={s.pendaftaran}>
                    <select value={pilihan} onChange={(e) => ubahFilter(e.target.value)} className={inputCls}>
                        <option value="">{s.semua}</option>
                        {props.pendaftarans.map((p) => (
                            <option key={p.id} value={p.id}>
                                {opsiPendaftaran(p)}
                            </option>
                        ))}
                    </select>
                </Field>
            </section>

            <section className={`${wadahTabel} mt-4`}>
                <div className="overflow-x-auto">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[22%]" />
                            <col className="w-[13%]" />
                            <col className="w-[42%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.pendaftaran}</th>
                                <th className={th}>{t('titikRekonsiliasi', 'Titik Rekonsiliasi')}</th>
                                <th className={th}>{t('daftarObat', 'Daftar Obat')}</th>
                                <th className={th}>{s.catatan}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {tampil.map((b) => {
                                const p = petaPendaftaran.get(b.pendaftaran_id);
                                return (
                                    <tr
                                        key={b.id}
                                        className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                    >
                                        <td className={`${td} break-words`}>
                                            <span className="font-medium">
                                                {p?.pasien?.nama ?? `#${b.pendaftaran_id}`}
                                            </span>
                                            {p?.nomor_register ? (
                                                <span className="block text-xs text-stone-500">{p.nomor_register}</span>
                                            ) : null}
                                        </td>
                                        <td className={`${td} break-words`}>{labelTitik(b.titik)}</td>
                                        <td className={`${td} break-words`}>
                                            {(b.daftar ?? []).map((o, i) => (
                                                <span key={i} className="block">
                                                    {o.name} — {o.dosis} ({o.rute})
                                                </span>
                                            ))}
                                        </td>
                                        <td className={`${td} break-words`}>{b.catatan ?? '—'}</td>
                                    </tr>
                                );
                            })}
                            {tampil.length === 0 ? (
                                <tr>
                                    <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
            </section>

            {bolehRekonsiliasi ? (
                <section className={`${wadahTabel} mt-4`}>
                    <h2 className="border-b border-stone-100 px-4 py-3 text-sm font-semibold dark:border-stone-800">
                        {s.tambah} {t('rekonsiliasiObat', 'Rekonsiliasi Obat')}
                    </h2>
                    <form
                        className="grid gap-4 px-4 py-4"
                        onSubmit={(e) => {
                            e.preventDefault();
                            kirim();
                        }}
                    >
                        {galatTampil.daftar ? (
                            <p className="text-sm font-medium text-red-700">{galatTampil.daftar}</p>
                        ) : null}
                        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                            <Field label={s.pendaftaran} error={galatTampil.pendaftaran_id}>
                                <select
                                    required
                                    value={pendaftaranId}
                                    onChange={(e) => setPendaftaranId(e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {props.pendaftarans.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {opsiPendaftaran(p)}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={t('titikRekonsiliasi', 'Titik Rekonsiliasi')} error={galatTampil.titik}>
                                <select
                                    required
                                    value={titik}
                                    onChange={(e) => setTitik(e.target.value)}
                                    className={inputCls}
                                >
                                    {props.titik.map((o) => (
                                        <option key={o.value} value={o.value}>
                                            {o.label}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.catatan} error={galatTampil.catatan}>
                                <input
                                    value={catatan}
                                    onChange={(e) => setCatatan(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>

                        <div>
                            <h3 className="mb-2 text-sm font-medium">{t('daftarObat', 'Daftar Obat')}</h3>
                            <div className="grid gap-3">
                                {daftar.map((b, i) => (
                                    <div key={i} className="grid items-start gap-3 sm:grid-cols-[1fr_1fr_1fr_auto]">
                                        <Field label={s.namaObat} error={galatTampil[`daftar.${i}.name`]}>
                                            <input
                                                required
                                                value={b.name}
                                                onChange={(e) => ubahBaris(i, 'name', e.target.value)}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={t('dosis', 'Dosis')} error={galatTampil[`daftar.${i}.dosis`]}>
                                            <input
                                                required
                                                value={b.dosis}
                                                onChange={(e) => ubahBaris(i, 'dosis', e.target.value)}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={t('rute', 'Rute')} error={galatTampil[`daftar.${i}.rute`]}>
                                            <input
                                                required
                                                value={b.rute}
                                                onChange={(e) => ubahBaris(i, 'rute', e.target.value)}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <button
                                            type="button"
                                            className={`${btnSecondary} mt-6`}
                                            disabled={daftar.length <= 1}
                                            onClick={() => hapusBaris(i)}
                                            aria-label={s.hapus}
                                        >
                                            <i className="fa-solid fa-trash" aria-hidden="true" />
                                        </button>
                                    </div>
                                ))}
                            </div>
                            <button type="button" className={`${btnSecondary} mt-3`} onClick={tambahBaris}>
                                <i className="fa-solid fa-plus" aria-hidden="true" />
                                {t('tambahObat', 'Tambah Obat')}
                            </button>
                        </div>

                        <div>
                            <button type="submit" className={btnPrimary} disabled={memproses || !pendaftaranId}>
                                {memproses ? s.memproses : s.simpan}
                            </button>
                        </div>
                    </form>
                </section>
            ) : null}
        </AppLayout>
    );
}
