import { router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { ambilJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisPenimbangan {
    id: number;
    pasien_id: number | null;
    nama_pasien: string | null;
    no_rm: string | null;
    tanggal: string;
    umur_bulan: number;
    jk: string;
    bb: number;
    tb: number | null;
    status_bb_u: string | null;
    status_tb_u: string | null;
    status_bb_tb: string | null;
    petugas: string | null;
}

interface BarisAcuan {
    id: number;
    bulan: number;
    bb_median_l: number;
    bb_median_p: number;
    tb_median_l: number;
    tb_median_p: number;
}

interface BarisPetugas {
    id: number;
    nama: string;
}

interface PasienPilihan {
    id: number;
    nama: string;
    no_rm: string;
    nik: string | null;
}

interface Props {
    daftar: Paged<BarisPenimbangan>;
    acuans: BarisAcuan[];
    petugas: BarisPetugas[];
}

export default function ProgGizi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { daftar, acuans, petugas } = props;
    const bolehTimbang = page.props.auth.permissions.includes('gizi.timbang');
    const bolehAcuan = page.props.auth.permissions.includes('gizi.create');

    const [cariPasien, setCariPasien] = useState('');
    const [pilihanPasien, setPilihanPasien] = useState<PasienPilihan[]>([]);
    const timerCari = useRef<number | undefined>(undefined);
    const [pasienId, setPasienId] = useState('');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [umurBulan, setUmurBulan] = useState('');
    const [jk, setJk] = useState('L');
    const [bb, setBb] = useState('');
    const [tb, setTb] = useState('');
    const [petugasNama, setPetugasNama] = useState('');
    const [petugasId, setPetugasId] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const [acuanTerbuka, setAcuanTerbuka] = useState(false);
    const [bulan, setBulan] = useState('');
    const [bbL, setBbL] = useState('');
    const [bbP, setBbP] = useState('');
    const [tbL, setTbL] = useState('');
    const [tbP, setTbP] = useState('');

    const cari = (kata: string) => {
        setCariPasien(kata);
        window.clearTimeout(timerCari.current);
        timerCari.current = window.setTimeout(() => {
            if (!kata.trim()) {
                setPilihanPasien([]);
                return;
            }
            void ambilJson<{ success: boolean; data: PasienPilihan[] }>(
                `/api/master/pasien/search?search=${encodeURIComponent(kata.trim())}&limit=20`,
            )
                .then((b) => setPilihanPasien(b.data ?? []))
                .catch(() => setPilihanPasien([]));
        }, 300);
    };

    const simpanTimbang = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/prog/gizi',
            {
                pasien_id: Number(pasienId),
                tanggal,
                umur_bulan: Number(umurBulan),
                jk,
                bb: Number(bb),
                tb: tb === '' ? null : Number(tb),
                petugas: petugasNama || null,
                petugas_id: petugasId ? Number(petugasId) : null,
            },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const simpanAcuan = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/prog/gizi/acuan',
            {
                bulan: Number(bulan),
                bb_median_l: Number(bbL),
                bb_median_p: Number(bbP),
                tb_median_l: Number(tbL),
                tb_median_p: Number(tbP),
            },
            {
                preserveScroll: true,
                onSuccess: () => setAcuanTerbuka(false),
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <div className="space-y-4">
                <div className="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <h1 className="mt-2 text-2xl font-bold">{s.giziBalita}</h1>
                        <p className="mt-1 text-sm text-stone-500">
                            {s.halamanDari
                                .replace('{a}', String(daftar.current_page))
                                .replace('{b}', String(daftar.last_page))
                                .replace('{n}', String(daftar.total))}
                        </p>
                    </div>
                    {bolehAcuan ? (
                        <button type="button" className={btnSecondary} onClick={() => setAcuanTerbuka((v) => !v)}>
                            <i className="fa-solid fa-scale-balanced" aria-hidden="true" />
                            {s.acuan}
                        </button>
                    ) : null}
                </div>
                <Flash />

                {acuanTerbuka ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <div className="grid gap-4 sm:grid-cols-3 lg:grid-cols-5">
                            <Field label={`${s.umurBulan} *`} error={galat.bulan}>
                                <input
                                    type="number"
                                    min={0}
                                    max={60}
                                    value={bulan}
                                    onChange={(e) => setBulan(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label="BB L *" error={galat.bb_median_l}>
                                <input
                                    type="number"
                                    step="any"
                                    value={bbL}
                                    onChange={(e) => setBbL(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label="BB P *" error={galat.bb_median_p}>
                                <input
                                    type="number"
                                    step="any"
                                    value={bbP}
                                    onChange={(e) => setBbP(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label="TB L *" error={galat.tb_median_l}>
                                <input
                                    type="number"
                                    step="any"
                                    value={tbL}
                                    onChange={(e) => setTbL(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label="TB P *" error={galat.tb_median_p}>
                                <input
                                    type="number"
                                    step="any"
                                    value={tbP}
                                    onChange={(e) => setTbP(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="mt-3 flex items-center justify-end">
                            <button type="button" className={btnPrimary} onClick={simpanAcuan} disabled={mengirim}>
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </section>
                ) : null}

                {bolehTimbang ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="mb-3 text-sm font-semibold">{s.penimbangan}</h2>
                        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                            <Field label={s.pasien} error={galat.pasien_id}>
                                <input
                                    value={cariPasien}
                                    onChange={(e) => cari(e.target.value)}
                                    placeholder={s.cariPasien}
                                    className={inputCls}
                                />
                                {pilihanPasien.length > 0 ? (
                                    <select
                                        value={pasienId}
                                        onChange={(e) => setPasienId(e.target.value)}
                                        size={Math.min(5, pilihanPasien.length)}
                                        className={`${inputCls} mt-1`}
                                        aria-label={s.pasien}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {pilihanPasien.map((p) => (
                                            <option key={p.id} value={p.id}>
                                                {p.no_rm} — {p.nama}
                                            </option>
                                        ))}
                                    </select>
                                ) : null}
                            </Field>
                            <Field label={s.tanggal} error={galat.tanggal}>
                                <input
                                    type="date"
                                    value={tanggal}
                                    onChange={(e) => setTanggal(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.umurBulan} error={galat.umur_bulan}>
                                <input
                                    type="number"
                                    min={0}
                                    max={60}
                                    value={umurBulan}
                                    onChange={(e) => setUmurBulan(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.jenisKelamin} error={galat.jk}>
                                <select value={jk} onChange={(e) => setJk(e.target.value)} className={inputCls}>
                                    <option value="L">{s.lakiLaki}</option>
                                    <option value="P">{s.perempuan}</option>
                                </select>
                            </Field>
                            <Field label={s.bb} error={galat.bb}>
                                <input
                                    type="number"
                                    step="any"
                                    value={bb}
                                    onChange={(e) => setBb(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.tb} error={galat.tb}>
                                <input
                                    type="number"
                                    step="any"
                                    value={tb}
                                    onChange={(e) => setTb(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={`${s.petugas} (teks)`} error={galat.petugas}>
                                <input
                                    value={petugasNama}
                                    onChange={(e) => setPetugasNama(e.target.value)}
                                    maxLength={100}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={`${s.petugas} (staff)`} error={galat.petugas_id}>
                                <select
                                    value={petugasId}
                                    onChange={(e) => setPetugasId(e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {petugas.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        </div>
                        <div className="mt-4 flex items-center justify-end">
                            <button
                                type="button"
                                className={btnPrimary}
                                onClick={simpanTimbang}
                                disabled={mengirim || !pasienId}
                            >
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </section>
                ) : null}

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[11%]" />
                            <col className="w-[20%]" />
                            <col className="w-[9%]" />
                            <col className="w-[8%]" />
                            <col className="w-[9%]" />
                            <col className="w-[9%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.tanggal}</th>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>{s.umurBulan}</th>
                                <th className={th}>{s.jenisKelamin}</th>
                                <th className={th}>{s.bb}</th>
                                <th className={th}>{s.tb}</th>
                                <th className={th}>{s.statusGizi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {daftar.data.map((d) => (
                                <tr
                                    key={d.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{d.tanggal.slice(0, 10)}</td>
                                    <td className="px-3 py-3 break-words">
                                        {d.nama_pasien || '—'}
                                        {d.no_rm ? (
                                            <span className="block text-xs text-stone-500">{d.no_rm}</span>
                                        ) : null}
                                    </td>
                                    <td className="px-3 py-3">{d.umur_bulan}</td>
                                    <td className="px-3 py-3">{d.jk}</td>
                                    <td className="px-3 py-3">{d.bb}</td>
                                    <td className="px-3 py-3">{d.tb ?? '—'}</td>
                                    <td className="px-3 py-3 text-xs break-words">
                                        {d.status_bb_u || '—'}
                                        {d.status_tb_u ? ` · TB/U ${d.status_tb_u}` : ''}
                                        {d.status_bb_tb ? ` · BB/TB ${d.status_bb_tb}` : ''}
                                    </td>
                                </tr>
                            ))}
                            {daftar.data.length === 0 ? (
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
                                .replace('{a}', String(daftar.current_page))
                                .replace('{b}', String(daftar.last_page))
                                .replace('{n}', String(daftar.total))}
                        </span>
                        <NomorHalaman
                            aktif={daftar.current_page}
                            total={daftar.last_page}
                            onPilih={(n) => router.visit(`/prog/gizi?page=${n}`, { preserveScroll: true })}
                        />
                    </div>
                </section>

                {acuans.length > 0 ? (
                    <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="border-b border-stone-100 px-4 py-3 text-sm font-semibold dark:border-stone-800">
                            {s.acuan}
                        </h2>
                        <table className="w-full table-fixed text-left text-sm">
                            <thead>
                                <tr className="border-b border-stone-200 dark:border-stone-800">
                                    <th className={th}>{s.umurBulan}</th>
                                    <th className={th}>BB L</th>
                                    <th className={th}>BB P</th>
                                    <th className={th}>TB L</th>
                                    <th className={th}>TB P</th>
                                </tr>
                            </thead>
                            <tbody>
                                {acuans.map((a) => (
                                    <tr
                                        key={a.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-2">{a.bulan}</td>
                                        <td className="px-3 py-2">{a.bb_median_l}</td>
                                        <td className="px-3 py-2">{a.bb_median_p}</td>
                                        <td className="px-3 py-2">{a.tb_median_l}</td>
                                        <td className="px-3 py-2">{a.tb_median_p}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </section>
                ) : null}
            </div>
        </AppLayout>
    );
}
