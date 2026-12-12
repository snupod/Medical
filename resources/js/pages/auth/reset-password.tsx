import { Form, Link, usePage } from '@inertiajs/react';

import { kamus } from '../../bahasa';

import AuthShell, { authBtnCls, authInputCls, KolomSandi } from '../../components/AuthShell';
import type { SharedProps } from '../../types';
import { Flash } from '../../components/Controls';

interface Props {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    const s = kamus[bahasa];
    return (
        <AuthShell>
            <h2 className="text-center text-lg font-semibold text-stone-800">{s.aturUlangJudul}</h2>
            <p className="mt-2 text-center text-sm text-stone-500">{s.aturUlangKeterangan}</p>

            <div className="mt-5">
                <Flash />
            </div>

            <Form action="/reset-password" method="post" className="mt-5 space-y-4">
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <div>
                            <div className="relative">
                                <label htmlFor="email" className="sr-only">
                                    Email
                                </label>
                                <i
                                    className="fa-solid fa-envelope pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-stone-400 text-xl"
                                    aria-hidden="true"
                                />
                                <input
                                    id="email"
                                    name="email"
                                    type="email"
                                    required
                                    autoComplete="email"
                                    defaultValue={email}
                                    placeholder={s.email}
                                    className={authInputCls}
                                />
                            </div>
                            {errors.email ? (
                                <p className="mt-1 text-xs font-medium text-red-700">{errors.email}</p>
                            ) : null}
                        </div>
                        <KolomSandi
                            id="password"
                            label={s.kataSandiBaru}
                            error={errors.password}
                            autoComplete="new-password"
                            autoFocus
                            bahasa={bahasa}
                        />
                        <KolomSandi
                            id="password_confirmation"
                            label={s.ulangiSandiBaru}
                            error={errors.password_confirmation}
                            autoComplete="new-password"
                        />
                        <button type="submit" className={authBtnCls} disabled={processing}>
                            {processing ? s.memproses : s.simpanSandiBaru}
                        </button>
                    </>
                )}
            </Form>

            <p className="mt-5 text-center text-sm text-stone-500">
                <Link href="/login" className="hover:text-teal-600 hover:underline">
                    {s.kembaliMasuk}
                </Link>
            </p>
        </AuthShell>
    );
}
