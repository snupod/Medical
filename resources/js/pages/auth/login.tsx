import { Form, Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import wordmark from '../../assets/wordmark.png';
import { kamus } from '../../bahasa';
import AuthShell, { authBtnCls, IkonMata, IkonSandi } from '../../components/AuthShell';
import { Flash, ToastAlert } from '../../components/Controls';
import type { SharedProps } from '../../types';

interface Props {
    status: string | null;
    canResetPassword: boolean;
}

function IkonPengguna() {
    return (
        <i
            className="fa-solid fa-user pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-stone-400 text-base"
            aria-hidden="true"
        />
    );
}

export default function Login({ canResetPassword }: Props) {
    const [tampilSandi, setTampilSandi] = useState(false);
    const { errors: galatHalaman, tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const pesanGalat = galatHalaman.login ?? galatHalaman.password ?? null;
    const [toastTampil, setToastTampil] = useState(false);
    const [toastKeluar, setToastKeluar] = useState(false);
    const [toastKunci, setToastKunci] = useState(0);

    const tutupToast = () => {
        setToastKeluar(true);
        window.setTimeout(() => {
            setToastTampil(false);
            setToastKeluar(false);
        }, 300);
    };

    useEffect(() => {
        if (!pesanGalat) return;
        setToastTampil(true);
        setToastKeluar(false);
        setToastKunci((lama) => lama + 1);
        const timer = window.setTimeout(tutupToast, 5000);
        return () => window.clearTimeout(timer);
        // tutupToast sengaja dibaca dari konteks terbaru lewat timer effect ini
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [galatHalaman, pesanGalat]);

    const inputDasar =
        'w-full rounded-lg border-0 py-4 pr-12 pl-11 text-base text-stone-900 outline-none placeholder:text-stone-400';
    const inputCls = `${inputDasar} bg-stone-100 focus:bg-white focus:ring-2 focus:ring-teal-500`;
    const inputClsGalat = `${inputDasar} bg-red-50 ring-2 ring-red-500 focus:bg-red-50 focus:ring-red-500`;

    return (
        <>
            {toastTampil && pesanGalat ? (
                <ToastAlert
                    jenis="galat"
                    pesan={pesanGalat}
                    kunci={toastKunci}
                    keluar={toastKeluar}
                    labelTutup={s.galatTutup}
                    onTutup={tutupToast}
                />
            ) : null}
            <AuthShell>
                <h2 className="text-center">
                    <img
                        src={wordmark}
                        alt="Medika Utama Hospital & Medical Center"
                        className="mx-auto w-72 max-w-full object-contain"
                    />
                </h2>
                <p className="mt-[0.5cm] text-center text-sm text-stone-500">{s.masukkanLogin}</p>

                <div className="mt-5">
                    <Flash />
                </div>

                <Form action="/login" method="post" resetOnError={['password']} className="mt-5 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <div className="relative">
                                    <label htmlFor="login" className="sr-only">
                                        Email atau nama pengguna
                                    </label>
                                    <IkonPengguna />
                                    <input
                                        id="login"
                                        name="login"
                                        required
                                        autoFocus
                                        autoComplete="username"
                                        placeholder={s.emailAtauUsername}
                                        className={errors.login ? inputClsGalat : inputCls}
                                    />
                                </div>
                            </div>
                            <div>
                                <div className="relative">
                                    <label htmlFor="password" className="sr-only">
                                        Kata sandi
                                    </label>
                                    <IkonSandi />
                                    <input
                                        id="password"
                                        name="password"
                                        type={tampilSandi ? 'text' : 'password'}
                                        required
                                        autoComplete="current-password"
                                        placeholder={s.kataSandi}
                                        className={errors.password || errors.login ? inputClsGalat : inputCls}
                                    />
                                    <button
                                        type="button"
                                        onClick={() => setTampilSandi((lama) => !lama)}
                                        aria-label={tampilSandi ? s.sembunyikanSandi : s.tampilkanSandi}
                                        aria-pressed={tampilSandi}
                                        className="absolute top-1/2 right-3 -translate-y-1/2 text-stone-400 hover:text-stone-600"
                                    >
                                        <IkonMata tampil={tampilSandi} />
                                    </button>
                                </div>
                            </div>
                            <div className="flex items-center justify-between text-sm">
                                <label className="flex items-center gap-2 text-stone-600">
                                    <input
                                        name="remember"
                                        type="checkbox"
                                        value="1"
                                        className="size-4 rounded accent-teal-600"
                                    />
                                    {s.ingatSaya}
                                </label>
                                {canResetPassword ? (
                                    <Link
                                        href="/forgot-password"
                                        className="text-stone-500 hover:text-teal-600 hover:underline"
                                    >
                                        {s.lupaKataSandi}
                                    </Link>
                                ) : null}
                            </div>
                            <button type="submit" className={authBtnCls} disabled={processing}>
                                {processing ? s.memproses : 'Login'}
                            </button>
                        </>
                    )}
                </Form>
            </AuthShell>
        </>
    );
}
