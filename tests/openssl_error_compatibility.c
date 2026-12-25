#include <assert.h>
#include <openssl/asn1err.h>
#include <openssl/err.h>
#include <openssl/pem.h>
#include <openssl/pemerr.h>
#include <openssl/proverr.h>
#include <openssl/ssl.h>
#include <openssl/sslerr.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>

static void expect_reason(unsigned long code, const char *expected)
{
    const char *message = ERR_reason_error_string(code);
    assert(message != NULL);
    assert(strcmp(message, expected) == 0);
}

static void *check_builtin_reasons(void *unused)
{
    (void)unused;
    assert(OPENSSL_init_ssl(OPENSSL_INIT_LOAD_SSL_STRINGS
                            | OPENSSL_INIT_LOAD_CRYPTO_STRINGS, NULL));
    expect_reason(ERR_PACK(ERR_LIB_SSL, 0, SSL_R_BAD_CHANGE_CIPHER_SPEC),
                  "bad change cipher spec");
    expect_reason(ERR_PACK(ERR_LIB_ASN1, 0, ASN1_R_WRONG_TAG), "wrong tag");
    expect_reason(ERR_PACK(ERR_LIB_PEM, 0, PEM_R_NO_START_LINE), "no start line");
    expect_reason(ERR_PACK(ERR_LIB_PROV, 0, PROV_R_INVALID_KEY_LENGTH), "invalid key length");
    return NULL;
}

int main(void)
{
    pthread_t peer;
    assert(pthread_create(&peer, NULL, check_builtin_reasons, NULL) == 0);
    check_builtin_reasons(NULL);
    assert(pthread_join(peer, NULL) == 0);

    SSL_CTX *context = SSL_CTX_new(TLS_method());
    assert(context != NULL);
    SSL_CTX_free(context);

    BIO *pem = BIO_new_mem_buf("invalid certificate", -1);
    assert(pem != NULL);
    assert(PEM_read_bio_X509(pem, NULL, NULL, NULL) == NULL);
    expect_reason(ERR_peek_last_error(), "no start line");
    ERR_clear_error();
    BIO_free(pem);

    int library = ERR_get_next_error_library();
    ERR_STRING_DATA custom[] = { { ERR_PACK(library, 0, 123), "custom diagnostic" }, { 0, NULL } };
    assert(ERR_load_strings_const(custom));
    expect_reason(custom[0].error, "custom diagnostic");
    assert(ERR_unload_strings(0, custom));
    assert(ERR_reason_error_string(custom[0].error) == NULL);
    puts("Verified concurrent OpenSSL error registration, TLS context and PEM diagnostics");
    return 0;
}
