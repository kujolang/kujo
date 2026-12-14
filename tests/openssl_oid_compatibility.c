#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <openssl/asn1.h>
#include <openssl/crypto.h>
#include <openssl/err.h>
#include <openssl/objects.h>

/* Read the exact pointer-based object table from the pinned source archive. */
typedef struct {
    const char *short_name, *long_name;
    int nid, length;
    const unsigned char *der;
    int flags;
} reference_object;

#define ASN1_OBJECT reference_object
#include "obj_dat.reference.h"
#undef ASN1_OBJECT

int main(void)
{
    unsigned int checked = 0;

    for (int nid = 0; nid < NUM_NID; nid++) {
        const reference_object *expected = &nid_objs[nid];
        ASN1_OBJECT *object = OBJ_nid2obj(nid);
        if (nid != NID_undef && expected->nid == NID_undef) {
            assert(object == NULL);
            ERR_clear_error();
            continue;
        }
        assert(object != NULL);
        assert(OBJ_dup(object) == object);
        assert(OBJ_nid2obj(nid) == object);
        assert(OBJ_obj2nid(object) == nid);
        assert(strcmp(OBJ_nid2sn(nid), expected->short_name) == 0);
        assert(strcmp(OBJ_nid2ln(nid), expected->long_name) == 0);
        assert(strcmp(OBJ_nid2sn(OBJ_sn2nid(expected->short_name)), expected->short_name) == 0);
        assert(strcmp(OBJ_nid2ln(OBJ_ln2nid(expected->long_name)), expected->long_name) == 0);
        assert(OBJ_length(object) == (size_t)expected->length);
        if (expected->length == 0) {
            assert(OBJ_get0_data(object) == NULL);
        } else {
            assert(memcmp(OBJ_get0_data(object), expected->der, (size_t)expected->length) == 0);
            unsigned char *encoded = NULL;
            int length = i2d_ASN1_OBJECT(object, &encoded);
            assert(length > expected->length);
            const unsigned char *read = encoded;
            ASN1_OBJECT *decoded = d2i_ASN1_OBJECT(NULL, &read, length);
            assert(decoded != NULL);
            assert(read == encoded + length);
            assert(OBJ_cmp(object, decoded) == 0);
            ASN1_OBJECT_free(decoded);
            OPENSSL_free(encoded);
        }
        ASN1_OBJECT_free(object);
        checked++;
    }

    const char *oid = "1.3.6.1.4.1.55555.249.7";
    int nid = OBJ_create(oid, "kujo-test-oid", "kujo test private object");
    assert(nid >= NUM_NID);
    assert(OBJ_txt2nid(oid) == nid);
    assert(OBJ_sn2nid("kujo-test-oid") == nid);
    assert(OBJ_ln2nid("kujo test private object") == nid);
    char text[64];
    assert(OBJ_obj2txt(text, sizeof text, OBJ_nid2obj(nid), 1) == (int)strlen(oid));
    assert(strcmp(text, oid) == 0);
    printf("Compared %u builtin OpenSSL objects and runtime registration with the pinned table\n",
        checked);
    return 0;
}
