import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { isi, kamus } from '../../../../bahasa';
import {
    btnDanger,
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
} from '../../../../components/Controls';
import { rupiah } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface TarifBaris {
    id: number;
    ruang_id: number | null;
    kode_kamar: string | null;
    nama_ruang: string;
    kelas: string;
    tarif_per_hari: number;
    aktif: boolean;
    ruang: { id: number; kode: string | null; nama: string } | null;
}

interface RuanganOpsi {
    id: number;
    kode: string | null;
    nama: string;
}

interface Props {
    daftar: Paged<TarifBaris>;
    ruangans: RuanganOpsi[];
}

const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
const td = 'px-3 py-3';
const wadahTabel =
    'overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900';
const KELAS_TARIF = ['1', '2', '3', 'VIP', 'VVIP'];

interface FormTarif {
    ruang_id: string;
    kode_kamar: string;
    nama_ruang: string;
    kelas: string;
    tarif_per_hari: string;
    aktif: boolean;
}

const formKosong: FormTarif = {
    ruang_id: '',
    kode_kamar: '',
    nama_ruang: '',
    kelas: '1',
    tarif_per_hari: '',
    aktif: true,
};

export default function TarifKamar(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const t = (kunci: string, cadangan: string) => (s as unknown as Record<string, string>)[kunci] ?? cadangan;
    const bolehKamar = page.props.auth.permissions.includes('rawat_inap.kamar');
    const judulTarif = t('tarifKamar', 'Tarif Kamar');

    const [modalBuka, setModalBuka] = useState(false);
    const [targetId, setTargetId] = useState<number | null>(null);
    const [form, setForm] = useState<FormTarif>(formKosong);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [memproses, setMemproses] = useState(false);

    const [hapusTarget, setHapusTarget] = useState<TarifBaris | null>(null);

    const bukaTambah = () => {
        setTargetId(null);
        setForm(formKosong);
        setGalat({});
        setModalBuka(true);
    };

    const bukaUbah = (b: TarifBaris) => {
        setTargetId(b.id);
        setForm({
            ruang_id: b.ruang_id != null ? String(b.ruang_id) : '',
            kode_kamar: b.kode_kamar ?? '',
            nama_ruang: b.nama_ruang,
            kelas: b.kelas,
            tarif_per_hari: String(b.tarif_per_hari),
            aktif: b.aktif,
        });
        setGalat({});
        setModalBuka(true);
    };

    const kirim = () => {
        const data: {
            ruang_id?: number;
            kode_kamar?: string;
            nama_ruang: string;
            kelas: string;
            tarif_per_hari: number;
            aktif: boolean;
        } = {
            ruang_id: form.ruang_id ? Number(form.ruang_id) : undefined,
            kode_kamar: form.kode_kamar.trim() ? form.kode_kamar.trim() : undefined,
            nama_ruang: form.nama_ruang.trim(),
            kelas: form.kelas,
            tarif_per_hari: Number(form.tarif_per_hari),
            aktif: form.aktif,
        };
        setMemproses(true);
        setGalat({});
        const opsi = {
            preserveScroll: true,
            onError: (e: Record<string, string>) => setGalat(e),
            onSuccess: () => setModalBuka(false),
            onFinish: () => setMemproses(false),
        };
        if (targetId != null) {
            router.put(`/rawat-inap/tarif-kamar/${targetId}`, data, opsi);
        } else {
            router.post('/rawat-inap/tarif-kamar', data, opsi);
        }
    };

    return (
        <AppLayout>
            <Flash />
            <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
                <h1 className="text-2xl font-bold">{judulTarif}</h1>
                {bolehKamar ? (
                    <button type="button" className={btnPrimary} onClick={bukaTambah}>
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.tambah} {judulTarif}
                    </button>
                ) : null}
            </div>
            <p className="mt-1 text-sm text-stone-500">{isi(s.jumlahData, { n: props.daftar.total })}</p>

            <section className={`${wadahTabel} mt-4`}>
                <div className="overflow-x-auto">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[24%]" />
                            <col className="w-[14%]" />
                            <col className="w-[10%]" />
                            <col className="w-[18%]" />
                            <col className="w-[12%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.namaRuang}</th>
                                <th className={th}>{t('kodeKamar', 'Kode Kamar')}</th>
                                <th className={th}>{s.kelas}</th>
                                <th className={`${th} text-right`}>{s.tarafPerHari}</th>
                                <th className={th}>{s.status}</th>
                                <th className={`${th} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.daftar.data.map((b) => (
                                <tr
                                    key={b.id}
                                    className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className={`${td} break-words`}>
                                        <span className="font-medium">{b.nama_ruang}</span>
                                        {b.ruang?.kode ? (
                                            <span className="block text-xs text-stone-500">{b.ruang.kode}</span>
                                        ) : null}
                                    </td>
                                    <td className={`${td} break-words`}>{b.kode_kamar ?? '—'}</td>
                                    <td className={td}>{b.kelas}</td>
                                    <td className={`${td} text-right whitespace-nowrap`}>
                                        {rupiah(Number(b.tarif_per_hari) || 0)}
                                    </td>
                                    <td className={td}>
                                        <span
                                            className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap ${
                                                b.aktif
                                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                                    : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'
                                            }`}
                                        >
                                            {b.aktif ? s.aktif : s.nonaktif}
                                        </span>
                                    </td>
                                    <td className={td}>
                                        {bolehKamar ? (
                                            <span className="flex flex-wrap items-center justify-end gap-1.5">
                                                <button
                                                    type="button"
                                                    className={btnSecondary}
                                                    onClick={() => bukaUbah(b)}
                                                >
                                                    <i className="fa-solid fa-pen" aria-hidden="true" />
                                                    {s.ubah}
                                                </button>
                                                <button
                                                    type="button"
                                                    className={btnDanger}
                                                    onClick={() => setHapusTarget(b)}
                                                >
                                                    <i className="fa-solid fa-trash" aria-hidden="true" />
                                                    {s.hapus}
                                                </button>
                                            </span>
                                        ) : (
                                            '—'
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {props.daftar.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {isi(s.halamanDari, {
                            a: props.daftar.current_page,
                            b: props.daftar.last_page,
                            n: props.daftar.total,
                        })}
                    </span>
                    <NomorHalaman
                        aktif={props.daftar.current_page}
                        total={props.daftar.last_page}
                        onPilih={(n) => router.get('/rawat-inap/tarif-kamar', { page: n }, { preserveScroll: true })}
                    />
                </div>
            </section>

            {modalBuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setModalBuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={targetId != null ? `${s.ubah} ${judulTarif}` : `${s.tambah} ${judulTarif}`}
                        className="w-full max-w-lg overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h3 className="font-semibold">
                                {targetId != null ? `${s.ubah} ${judulTarif}` : `${s.tambah} ${judulTarif}`}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setModalBuka(false)}
                                aria-label={s.galatTutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <form
                            className="grid gap-4 px-5 py-4 sm:grid-cols-2"
                            onSubmit={(e) => {
                                e.preventDefault();
                                kirim();
                            }}
                        >
                            <Field label={s.ruang} error={galat.ruang_id}>
                                <select
                                    value={form.ruang_id}
                                    onChange={(e) => setForm({ ...form, ruang_id: e.target.value })}
                                    className={inputCls}
                                >
                                    <option value="">{s.kosong}</option>
                                    {props.ruangans.map((r) => (
                                        <option key={r.id} value={r.id}>
                                            {r.nama}
                                            {r.kode ? ` (${r.kode})` : ''}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={t('kodeKamar', 'Kode Kamar')} error={galat.kode_kamar}>
                                <input
                                    value={form.kode_kamar}
                                    onChange={(e) => setForm({ ...form, kode_kamar: e.target.value })}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.namaRuang} error={galat.nama_ruang}>
                                <input
                                    required
                                    value={form.nama_ruang}
                                    onChange={(e) => setForm({ ...form, nama_ruang: e.target.value })}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.kelas} error={galat.kelas}>
                                <select
                                    required
                                    value={form.kelas}
                                    onChange={(e) => setForm({ ...form, kelas: e.target.value })}
                                    className={inputCls}
                                >
                                    {KELAS_TARIF.map((k) => (
                                        <option key={k} value={k}>
                                            {k}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.tarafPerHari} error={galat.tarif_per_hari}>
                                <input
                                    type="number"
                                    required
                                    min={0}
                                    step="any"
                                    value={form.tarif_per_hari}
                                    onChange={(e) => setForm({ ...form, tarif_per_hari: e.target.value })}
                                    className={inputCls}
                                />
                            </Field>
                            <label className="flex items-center gap-2 self-center text-sm font-medium text-stone-700 dark:text-stone-200">
                                <input
                                    type="checkbox"
                                    checked={form.aktif}
                                    onChange={(e) => setForm({ ...form, aktif: e.target.checked })}
                                    className="size-4"
                                />
                                {s.aktif}
                            </label>
                            <div className="flex items-center justify-end gap-2 sm:col-span-2">
                                <button type="button" className={btnSecondary} onClick={() => setModalBuka(false)}>
                                    {s.batal}
                                </button>
                                <button type="submit" className={btnPrimary} disabled={memproses}>
                                    {memproses ? s.memproses : s.simpan}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            ) : null}

            <ModalHapus
                judul={`${s.hapus} ${judulTarif}`}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.hapus}
                terbuka={hapusTarget != null}
                onBatal={() => setHapusTarget(null)}
                onYa={() => {
                    if (!hapusTarget) return;
                    const id = hapusTarget.id;
                    setHapusTarget(null);
                    router.delete(`/rawat-inap/tarif-kamar/${id}`, { preserveScroll: true });
                }}
            />
        </AppLayout>
    );
}
