import { usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import logoLogin from '../assets/logo.png';

import type { SharedProps } from '../types';

/** Kelas input bersama halaman auth (latar abu, tinggi besar, ikon di kiri). */
export const authInputCls =
    'w-full rounded-lg border-0 bg-stone-100 py-4 pr-12 pl-11 text-base text-stone-900 outline-none placeholder:text-stone-400 focus:bg-white focus:ring-2 focus:ring-teal-500';

/** Kelas tombol utama auth: pill gradien biru-teal senada logo. */
export const authBtnCls =
    'w-full rounded-full bg-gradient-to-r from-blue-700 via-cyan-600 to-teal-500 py-4 text-sm font-bold tracking-widest text-white uppercase shadow-md transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50';

/**
 * Panel kiri halaman auth: logo besar di tengah panel.
 * Logo terunggah fasilitas bila ada, selain itu logo bawaan (`assets/logo.png`).
 */
function PanelLogo() {
    const { web_setting } = usePage<SharedProps>().props;
    return (
        <div
            className="relative flex h-32 items-center justify-center overflow-hidden bg-gradient-to-br from-sky-50 via-white to-teal-50 sm:h-40 md:h-auto"
            aria-hidden="true"
        >
            <img
                src={web_setting?.profile_image ? `/setting/${web_setting.profile_image}` : logoLogin}
                alt=""
                className="max-h-[75%] w-auto max-w-[62%] object-contain"
            />
        </div>
    );
}

/** Ikon mata untuk toggle lihat/sembunyikan sandi, dipakai semua input sandi auth. */
export function IkonMata({ tampil }: { tampil: boolean }) {
    return <i className={`${tampil ? 'fa-solid fa-eye' : 'fa-solid fa-eye-slash'} text-base`} aria-hidden="true" />;
}

/** Ikon gembok untuk input sandi, dipakai semua halaman auth. */
export function IkonSandi() {
    return (
        <i
            className="fa-solid fa-lock pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-base text-stone-400"
            aria-hidden="true"
        />
    );
}

interface KolomSandiProps {
    id: string;
    label: string;
    error?: string;
    autoComplete?: string;
    autoFocus?: boolean;
    defaultValue?: string;
    bahasa?: 'id' | 'en';
}

/** Input sandi bergaya auth dengan toggle lihat/sembunyi (ikon mata). */
export function KolomSandi({
    id,
    label,
    error,
    autoComplete,
    autoFocus,
    defaultValue,
    bahasa = 'id',
}: KolomSandiProps) {
    const [tampil, setTampil] = useState(false);
    return (
        <div>
            <div className="relative">
                <label htmlFor={id} className="sr-only">
                    {label}
                </label>
                <IkonSandi />
                <input
                    id={id}
                    name={id}
                    type={tampil ? 'text' : 'password'}
                    required
                    autoComplete={autoComplete}
                    autoFocus={autoFocus}
                    defaultValue={defaultValue}
                    placeholder={label}
                    className={authInputCls}
                />
                <button
                    type="button"
                    onClick={() => setTampil((lama) => !lama)}
                    aria-label={
                        tampil
                            ? `${bahasa === 'en' ? 'Hide' : 'Sembunyikan'} ${label.toLowerCase()}`
                            : `${bahasa === 'en' ? 'Show' : 'Tampilkan'} ${label.toLowerCase()}`
                    }
                    aria-pressed={tampil}
                    className="absolute top-1/2 right-3 -translate-y-1/2 text-stone-400 hover:text-stone-600"
                >
                    <IkonMata tampil={tampil} />
                </button>
            </div>
            {error ? <p className="mt-1 text-xs font-medium text-red-700">{error}</p> : null}
        </div>
    );
}

export default function AuthShell({ children }: { children: ReactNode }) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-gradient-to-br from-blue-800 via-cyan-600 to-teal-500 px-3 py-6 sm:px-4 sm:py-10">
            <div className="grid w-full max-w-6xl overflow-hidden rounded-2xl bg-white shadow-2xl md:min-h-[750px] md:grid-cols-[1.4fr_1fr]">
                <PanelLogo />
                <div className="flex flex-col justify-center px-5 py-8 sm:px-8 sm:py-12">
                    <div className="mx-auto w-full max-w-[446px] translate-x-[1px]">{children}</div>
                </div>
            </div>
        </div>
    );
}
