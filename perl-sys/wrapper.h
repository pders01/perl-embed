/*
 * Wrapper header for bindgen.
 *
 * Perl's public API is largely macros. This header includes perl.h
 * and then declares thin C wrapper functions (in shim.c) that expose
 * macro-based APIs as real callable functions for FFI.
 *
 * With MULTIPLICITY, all shim functions take a PerlInterpreter* (pTHX)
 * as their first argument. Without it, they use the implicit global.
 */

#include "EXTERN.h"
#include "perl.h"
#include "XSUB.h"

#ifdef MULTIPLICITY
#  define PE_pTHX   PerlInterpreter *interp
#  define PE_pTHX_  PerlInterpreter *interp,
#else
#  define PE_pTHX   void
#  define PE_pTHX_
#endif

/* SV accessors */
IV pe_SvIV(PE_pTHX_ SV *sv);
UV pe_SvUV(PE_pTHX_ SV *sv);
NV pe_SvNV(PE_pTHX_ SV *sv);
char *pe_SvPV(PE_pTHX_ SV *sv, STRLEN *len);
int pe_SvTRUE(PE_pTHX_ SV *sv);
int pe_SvOK(PE_pTHX_ SV *sv);
IV pe_SvTYPE(SV *sv);

/* SV creators */
SV *pe_newSViv(PE_pTHX_ IV iv);
SV *pe_newSVuv(PE_pTHX_ UV uv);
SV *pe_newSVnv(PE_pTHX_ NV nv);
SV *pe_newSVpv(PE_pTHX_ const char *s, STRLEN len);
SV *pe_newSVpvn(PE_pTHX_ const char *s, STRLEN len);
SV *pe_sv_newmortal(PE_pTHX);

/* SV reference counting */
SV *pe_SvREFCNT_inc(SV *sv);
void pe_SvREFCNT_dec(PE_pTHX_ SV *sv);

/* AV (array) accessors */
SSize_t pe_av_len(PE_pTHX_ AV *av);
SV **pe_av_fetch(PE_pTHX_ AV *av, SSize_t key, I32 lval);
void pe_av_push(PE_pTHX_ AV *av, SV *val);
AV *pe_newAV(PE_pTHX);

/* HV (hash) accessors */
SV **pe_hv_fetch(PE_pTHX_ HV *hv, const char *key, U32 klen, I32 lval);
SV **pe_hv_store(PE_pTHX_ HV *hv, const char *key, U32 klen, SV *val, U32 hash);
HV *pe_newHV(PE_pTHX);

/* Eval/call wrappers that handle pTHX for us */
SV *pe_eval_pv(PE_pTHX_ const char *code, I32 croak_on_error);
SV *pe_get_sv(PE_pTHX_ const char *name, I32 flags);
AV *pe_get_av(PE_pTHX_ const char *name, I32 flags);
HV *pe_get_hv(PE_pTHX_ const char *name, I32 flags);

/* DynaLoader bootstrap — pass to perl_parse to enable XS module loading */
EXTERN_C void pe_xs_init(pTHX);

/* Runtime initialization / shutdown (must call once per process) */
void pe_sys_init3(int *argc, char ***argv, char ***env);
void pe_sys_term(void);

/* Set the current interpreter context (required with MULTIPLICITY) */
void pe_set_context(PerlInterpreter *interp);

/* Report whether this Perl was built with MULTIPLICITY */
int pe_has_multiplicity(void);
