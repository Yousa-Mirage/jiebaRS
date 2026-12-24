// We need to forward routine registration from C to Rust
// to avoid the linker removing the static library.

#include <R_ext/Rdynload.h>

void R_init_jieba_rs_extendr(DllInfo *dll);
void register_extendr_panic_hook(void);

void R_init_jiebaRS(DllInfo *dll) {
    register_extendr_panic_hook();
    R_init_jieba_rs_extendr(dll);
    // extendr turns this off, but R CMD check asks for it. All `.Call()`s in
    // R/extendr-wrappers.R use registered symbols, not strings.
    R_forceSymbols(dll, TRUE);
}
