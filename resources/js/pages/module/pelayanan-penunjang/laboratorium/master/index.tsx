import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
} from '../../../../../components/Controls';
import AppLayout from '../../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../../types';

interface BarisRentang {
    id: number;
    lab_parameter_id: number;
    jenis_kelamin: string | null;
    usia_min_bulan: number | null;
    usia_max_bulan: number | null;
    nilai_min: number | null;
    nilai_max: number | null;
    nilai_min_kritis: number | null;
    nilai_max_kritis: number | null;
    catatan: string | null;
    aktif: boolean;
    terverifikasi: boolean;
}

interface BarisParameter {
    id: number;
    kode: string;
    nama: string;
    satuan: string | null;
    loinc: string | null;
    metode: string | null;
    numerik: boolean;
    aktif: boolean;
    urutan: number;
    rentangs: BarisRentang[];
}

interface Props {
    parameters: Paged<BarisParameter>;
    filters: { cari: string };
    canManage: boolean;
    dapatVerifikasi: boolean;
}

type NilaiForm = Record<string, string>;

const parameterAwal = (sumber?: BarisParameter | null): NilaiForm => ({
    kode: sumber?.kode ?? '',
    nama: sumber?.nama ?? '',
    satuan: sumber?.satuan ?? '',
    loinc: sumber?.loinc ?? '',
    metode: sumber?.metode ?? '',
    numerik: sumber ? String(sumber.numerik) : 'true',
    aktif: sumber ? String(sumber.aktif) : 'true',
    urutan: sumber ? String(sumber.urutan) : '',
});

const rentangAwal = (sumber?: BarisRentang | null): NilaiForm => ({
    jenis_kelamin: sumber?.jenis_kelamin ?? '',
    usia_min_bulan: sumber?.usia_min_bulan == null ? '' : String(sumber.usia_min_bulan),
    usia_max_bulan: sumber?.usia_max_bulan == null ? '' : String(sumber.usia_max_bulan),
    nilai_min: sumber?.nilai_min == null ? '' : String(sumber.nilai_min),
    nilai_max: sumber?.nilai_max == null ? '' : String(sumber.nilai_max),
    nilai_min_kritis: sumber?.nilai_min_kritis == null ? '' : String(sumber.nilai_min_kritis),
    nilai_max_kritis: sumber?.nilai_max_kritis == null ? '' : String(sumber.nilai_max_kritis),
    catatan: sumber?.catatan ?? '',
    aktif: sumber ? String(sumber.aktif) : 'true',
});

function angkaAtauNull(v: string): number | null {
    return v.trim() === '' ? null : Number(v);
}

export default function LaboratoriumMaster(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { parameters, canManage, dapatVerifikasi } = props;

    const [cari, setCari] = useState(props.filters.cari);
    const [formParameter, setFormParameter] = useState<{ sunting: BarisParameter | null } | null>(null);
    const [formRentang, setFormRentang] = useState<{ parameterId: number; sunting: BarisRentang | null } | null>(null);
    const [hapusParameter, setHapusParameter] = useState<BarisParameter | null>(null);
    const [hapusRentang, setHapusRentang] = useState<BarisRentang | null>(null);

    const saring = (halaman = 1) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (cari.trim()) kueri.cari = cari.trim();
        router.get('/pelayanan-penunjang/laboratorium-master', kueri, {
            preserveState: true,
            preserveScroll: true,
            replace: true,
        });
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">
                        {s.laboratorium} — {s.kelolaMaster}
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(parameters.current_page))
                            .replace('{b}', String(parameters.last_page))
                            .replace('{n}', String(parameters.total))}
                    </p>
                </div>
                {canManage ? (
                    <button type="button" className={btnPrimary} onClick={() => setFormParameter({ sunting: null })}>
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.tambah} {s.parameter}
                    </button>
                ) : null}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <input
                        value={cari}
                        onChange={(e) => setCari(e.target.value)}
                        onKeyDown={(e) => {
                            if (e.key === 'Enter') saring();
                        }}
                        placeholder={s.cariUmum}
                        aria-label={s.cariUmum}
                        className={`${inputCls} max-w-xs`}
                    />
                    <button type="button" className={btnSecondary} onClick={() => saring()}>
                        {s.tombolCari}
                    </button>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[11%]" />
                        <col className="w-[20%]" />
                        <col className="w-[9%]" />
                        <col className="w-[12%]" />
                        <col className="w-[8%]" />
                        <col />
                        <col className="w-[10%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.kode}</th>
                            <th className={th}>{s.nama}</th>
                            <th className={th}>{s.satuan}</th>
                            <th className={th}>{s.metode}</th>
                            <th className={th}>{s.aktif}</th>
                            <th className={th}>{s.rentangRujukan}</th>
                            <th className={`${th} text-right`}>{s.aksi}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {parameters.data.map((p) => (
                            <tr
                                key={p.id}
                                className="border-b border-stone-100 align-top last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 font-mono text-xs break-all">{p.kode}</td>
                                <td className="px-3 py-3 break-words">
                                    {p.nama}
                                    {p.loinc ? <span className="block text-xs text-stone-500">{p.loinc}</span> : null}
                                </td>
                                <td className="px-3 py-3">{p.satuan || '—'}</td>
                                <td className="px-3 py-3 break-words">{p.metode || '—'}</td>
                                <td className="px-3 py-3">{p.aktif ? s.ya : s.tidakBerlaku}</td>
                                <td className="px-3 py-3">
                                    {p.rentangs.length === 0 ? (
                                        <span className="text-stone-500">—</span>
                                    ) : (
                                        <ul className="space-y-1 text-xs">
                                            {p.rentangs.map((r) => (
                                                <li key={r.id} className="flex flex-wrap items-center gap-1.5">
                                                    <span>
                                                        {r.jenis_kelamin ?? '*'}: {r.nilai_min ?? '–'}–
                                                        {r.nilai_max ?? '–'}
                                                        {r.terverifikasi ? ' ✓' : ''}
                                                    </span>
                                                    {dapatVerifikasi ? (
                                                        r.terverifikasi ? (
                                                            <button
                                                                type="button"
                                                                className="font-medium text-red-600 hover:underline"
                                                                onClick={() =>
                                                                    router.delete(
                                                                        `/pelayanan-penunjang/laboratorium-master/rentang/${r.id}/verifikasi`,
                                                                        { preserveScroll: true },
                                                                    )
                                                                }
                                                            >
                                                                {s.batal}
                                                            </button>
                                                        ) : (
                                                            <button
                                                                type="button"
                                                                className="font-medium text-teal-700 hover:underline dark:text-teal-300"
                                                                onClick={() =>
                                                                    router.post(
                                                                        `/pelayanan-penunjang/laboratorium-master/rentang/${r.id}/verifikasi`,
                                                                        {},
                                                                        { preserveScroll: true },
                                                                    )
                                                                }
                                                            >
                                                                {s.verifikasi}
                                                            </button>
                                                        )
                                                    ) : null}
                                                    {canManage ? (
                                                        <>
                                                            <button
                                                                type="button"
                                                                className="font-medium text-stone-600 hover:underline dark:text-stone-300"
                                                                onClick={() =>
                                                                    setFormRentang({ parameterId: p.id, sunting: r })
                                                                }
                                                            >
                                                                {s.ubah}
                                                            </button>
                                                            <button
                                                                type="button"
                                                                className="font-medium text-red-600 hover:underline"
                                                                onClick={() => setHapusRentang(r)}
                                                            >
                                                                {s.hapus}
                                                            </button>
                                                        </>
                                                    ) : null}
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                    {canManage ? (
                                        <button
                                            type="button"
                                            className="mt-1.5 inline-flex items-center gap-1 text-xs font-medium text-teal-700 hover:underline dark:text-teal-300"
                                            onClick={() => setFormRentang({ parameterId: p.id, sunting: null })}
                                        >
                                            <i className="fa-solid fa-plus" aria-hidden="true" />
                                            {s.rentangRujukan}
                                        </button>
                                    ) : null}
                                </td>
                                <td className="px-3 py-3 text-right">
                                    {canManage ? (
                                        <span className="flex justify-end gap-1.5">
                                            <button
                                                type="button"
                                                className={btnSecondary}
                                                onClick={() => setFormParameter({ sunting: p })}
                                            >
                                                {s.ubah}
                                            </button>
                                            <button
                                                type="button"
                                                className="inline-flex items-center justify-center gap-2 rounded-md border border-red-300 bg-white px-4 py-2 text-sm font-medium text-red-700 shadow-sm hover:bg-red-50 dark:border-red-900 dark:bg-stone-800"
                                                onClick={() => setHapusParameter(p)}
                                            >
                                                {s.hapus}
                                            </button>
                                        </span>
                                    ) : (
                                        '—'
                                    )}
                                </td>
                            </tr>
                        ))}
                        {parameters.data.length === 0 ? (
                            <tr>
                                <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halamanDari
                            .replace('{a}', String(parameters.current_page))
                            .replace('{b}', String(parameters.last_page))
                            .replace('{n}', String(parameters.total))}
                    </span>
                    <NomorHalaman
                        aktif={parameters.current_page}
                        total={parameters.last_page}
                        onPilih={(n) => saring(n)}
                    />
                </div>
            </section>

            {formParameter ? (
                <ModalParameter sunting={formParameter.sunting} onTutup={() => setFormParameter(null)} />
            ) : null}
            {formRentang ? (
                <ModalRentang
                    parameterId={formRentang.parameterId}
                    sunting={formRentang.sunting}
                    onTutup={() => setFormRentang(null)}
                />
            ) : null}
            {hapusParameter ? (
                <ModalHapus
                    judul={s.hapusJudul.replace('{judul}', s.parameter)}
                    keterangan={s.hapusKonfirmasi.replace('{judul}', `${s.parameter} ${hapusParameter.nama}`)}
                    labelBatal={s.batal}
                    labelHapus={s.hapus}
                    terbuka
                    onBatal={() => setHapusParameter(null)}
                    onYa={() =>
                        router.delete(`/pelayanan-penunjang/laboratorium-master/parameter/${hapusParameter.id}`, {
                            preserveScroll: true,
                            onSuccess: () => setHapusParameter(null),
                        })
                    }
                />
            ) : null}
            {hapusRentang ? (
                <ModalHapus
                    judul={s.hapusJudul.replace('{judul}', s.rentangRujukan)}
                    keterangan={s.hapusKeterangan}
                    labelBatal={s.batal}
                    labelHapus={s.hapus}
                    terbuka
                    onBatal={() => setHapusRentang(null)}
                    onYa={() =>
                        router.delete(`/pelayanan-penunjang/laboratorium-master/rentang/${hapusRentang.id}`, {
                            preserveScroll: true,
                            onSuccess: () => setHapusRentang(null),
                        })
                    }
                />
            ) : null}
        </AppLayout>
    );
}

function Bingkai({
    judul,
    onTutup,
    onSimpan,
    mengirim,
    children,
}: {
    judul: string;
    onTutup: () => void;
    onSimpan: () => void;
    mengirim: boolean;
    children: React.ReactNode;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
            onMouseDown={(e) => {
                if (e.target === e.currentTarget) onTutup();
            }}
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label={judul}
                className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
            >
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h2 className="font-semibold">{judul}</h2>
                    <button
                        type="button"
                        onClick={onTutup}
                        aria-label={s.tutup}
                        className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                    </button>
                </div>
                <div className="overflow-y-auto px-5 py-4">{children}</div>
                <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                    <button type="button" className={btnSecondary} onClick={onTutup}>
                        {s.batal}
                    </button>
                    <button type="button" className={btnPrimary} onClick={onSimpan} disabled={mengirim}>
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
        </div>
    );
}

function ModalParameter({ sunting, onTutup }: { sunting: BarisParameter | null; onTutup: () => void }) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [nilai, setNilai] = useState<NilaiForm>(() => parameterAwal(sunting));
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);
    const ubah = (kunci: string, v: string) => setNilai((lama) => ({ ...lama, [kunci]: v }));

    const simpan = () => {
        const badan = {
            kode: nilai.kode,
            nama: nilai.nama,
            satuan: nilai.satuan || null,
            loinc: nilai.loinc || null,
            metode: nilai.metode || null,
            numerik: nilai.numerik === 'true',
            aktif: nilai.aktif === 'true',
            urutan: angkaAtauNull(nilai.urutan),
        };
        setMengirim(true);
        setGalat({});
        const opsi = {
            preserveScroll: true,
            onSuccess: onTutup,
            onError: (e: Record<string, string>) => setGalat(e),
            onFinish: () => setMengirim(false),
        };
        if (sunting) router.put(`/pelayanan-penunjang/laboratorium-master/parameter/${sunting.id}`, badan, opsi);
        else router.post('/pelayanan-penunjang/laboratorium-master/parameter', badan, opsi);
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
        <Bingkai
            judul={sunting ? `${s.ubah} ${s.parameter}` : `${s.tambah} ${s.parameter}`}
            onTutup={onTutup}
            onSimpan={simpan}
            mengirim={mengirim}
        >
            <div className="grid gap-4 sm:grid-cols-2">
                {input('kode', `${s.kode} *`, { required: true, maxLength: 50 })}
                {input('nama', `${s.nama} *`, { required: true, maxLength: 150 })}
                {input('satuan', s.satuan, { maxLength: 30 })}
                {input('loinc', 'LOINC', { maxLength: 30 })}
                {input('metode', s.metode, { maxLength: 100 })}
                {input('urutan', s.urutan, { type: 'number', min: 0, max: 9999 })}
                <label className="flex items-center gap-2 self-end pb-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                    <input
                        type="checkbox"
                        checked={nilai.numerik === 'true'}
                        onChange={(e) => ubah('numerik', String(e.target.checked))}
                        className="size-4 accent-teal-700"
                    />
                    {s.numerik}
                </label>
                <label className="flex items-center gap-2 self-end pb-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                    <input
                        type="checkbox"
                        checked={nilai.aktif === 'true'}
                        onChange={(e) => ubah('aktif', String(e.target.checked))}
                        className="size-4 accent-teal-700"
                    />
                    {s.aktif}
                </label>
            </div>
        </Bingkai>
    );
}

function ModalRentang({
    parameterId,
    sunting,
    onTutup,
}: {
    parameterId: number;
    sunting: BarisRentang | null;
    onTutup: () => void;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [nilai, setNilai] = useState<NilaiForm>(() => rentangAwal(sunting));
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);
    const ubah = (kunci: string, v: string) => setNilai((lama) => ({ ...lama, [kunci]: v }));

    const simpan = () => {
        const badan = {
            lab_parameter_id: parameterId,
            jenis_kelamin: nilai.jenis_kelamin || null,
            usia_min_bulan: angkaAtauNull(nilai.usia_min_bulan),
            usia_max_bulan: angkaAtauNull(nilai.usia_max_bulan),
            nilai_min: angkaAtauNull(nilai.nilai_min),
            nilai_max: angkaAtauNull(nilai.nilai_max),
            nilai_min_kritis: angkaAtauNull(nilai.nilai_min_kritis),
            nilai_max_kritis: angkaAtauNull(nilai.nilai_max_kritis),
            catatan: nilai.catatan || null,
            aktif: nilai.aktif === 'true',
        };
        setMengirim(true);
        setGalat({});
        const opsi = {
            preserveScroll: true,
            onSuccess: onTutup,
            onError: (e: Record<string, string>) => setGalat(e),
            onFinish: () => setMengirim(false),
        };
        if (sunting) router.put(`/pelayanan-penunjang/laboratorium-master/rentang/${sunting.id}`, badan, opsi);
        else router.post('/pelayanan-penunjang/laboratorium-master/rentang', badan, opsi);
    };

    const input = (kunci: string, label: string, propsInput: React.InputHTMLAttributes<HTMLInputElement> = {}) => (
        <Field label={label} error={galat[kunci]}>
            <input
                type="number"
                step="any"
                value={nilai[kunci] ?? ''}
                onChange={(e) => ubah(kunci, e.target.value)}
                className={inputCls}
                {...propsInput}
            />
        </Field>
    );

    return (
        <Bingkai
            judul={sunting ? `${s.ubah} ${s.rentangRujukan}` : `${s.tambah} ${s.rentangRujukan}`}
            onTutup={onTutup}
            onSimpan={simpan}
            mengirim={mengirim}
        >
            <div className="grid gap-4 sm:grid-cols-2">
                <Field label={s.jenisKelamin} error={galat.jenis_kelamin}>
                    <select
                        value={nilai.jenis_kelamin}
                        onChange={(e) => ubah('jenis_kelamin', e.target.value)}
                        className={inputCls}
                    >
                        <option value="">*</option>
                        <option value="L">{s.lakiLaki}</option>
                        <option value="P">{s.perempuan}</option>
                    </select>
                </Field>
                <label className="flex items-center gap-2 self-end pb-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                    <input
                        type="checkbox"
                        checked={nilai.aktif === 'true'}
                        onChange={(e) => ubah('aktif', String(e.target.checked))}
                        className="size-4 accent-teal-700"
                    />
                    {s.aktif}
                </label>
                {input('usia_min_bulan', s.usiaMin)}
                {input('usia_max_bulan', s.usiaMax)}
                {input('nilai_min', s.nilaiMin)}
                {input('nilai_max', s.nilaiMax)}
                {input('nilai_min_kritis', s.nilaiMinKritis)}
                {input('nilai_max_kritis', s.nilaiMaxKritis)}
                <div className="sm:col-span-2">
                    <Field label={s.catatan} error={galat.catatan}>
                        <input
                            value={nilai.catatan}
                            onChange={(e) => ubah('catatan', e.target.value)}
                            maxLength={500}
                            className={inputCls}
                        />
                    </Field>
                </div>
            </div>
        </Bingkai>
    );
}
