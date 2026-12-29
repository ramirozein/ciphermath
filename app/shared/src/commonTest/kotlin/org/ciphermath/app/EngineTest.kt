package org.ciphermath.app

import kotlin.test.*
import kotlinx.serialization.json.*

class EngineTest {
    private val tools = loadTools().associateBy { it.id }
    private val phrase = "This is a local test!"
    private val protected = mapOf("passphrase" to phrase,"confirmation" to phrase)
    private val sample = "Café 世界"
    private fun run(id: String, mode: String, fields: Map<String,String> = emptyMap(), file: Document? = null,
                    attachment: Document? = null) = Request(tools.getValue(id), mode, fields, file, attachment,
        listOf("Uppercase","Numbers"),emptyList()).run()

    @Test fun catalogAndTextTools() {
        assertEquals(16,tools.size)
        assertEquals(setOf("signatures"),searchTools("Ed25519","Security"))
        val hash = run("hash","Generate",mapOf("content" to "abc","algorithm" to "SHA-256"))
        assertEquals("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",hash.data.text("digest"))
        assertEquals("616263",run("encoding","Encode",mapOf("text" to "abc","format" to "Hex")).data.text("result"))
        assertEquals(3,run("identifiers","Generate",mapOf("count" to "3","kind" to "ulid")).data.strings("identifiers").size)
        assertEquals(10,run("cron","Preview",mapOf("expression" to "@daily","zone" to "UTC")).data.strings("runs").size)
        assertEquals("false",run("jwt","Inspect",mapOf("token" to "e30.eyJleHAiOjF9.AA")).data.text("verified"))
        assertEquals(1,run("regex","Test",mapOf("pattern" to "世","subject" to sample,"flags" to "g")).data["matches"]!!.jsonArray.size)
        val password=run("password-generator","Generate",mapOf("length" to "24")).data.text("password")
        assertEquals("24",run("password-strength","Analyze",mapOf("password" to password)).data.text("length"))
        assertFails { run("identifiers","Generate",mapOf("kind" to "uuid","count" to "0")) }
    }

    @Test fun localFilesAndSignatures() {
        val input=Document("test.bin",byteArrayOf(10,0,-1,42))
        val encoded=run("base64","Encode",mapOf("source" to "File"),input).file!!
        assertContentEquals(input.bytes,run("base64","Decode",mapOf("source" to "File"),encoded).file!!.bytes)
        val encrypted=run("file-encryption","Encrypt",protected + ("algorithm" to "AES-256-GCM"),input).file!!
        assertContentEquals(input.bytes,run("file-encryption","Decrypt",protected,encrypted).file!!.bytes)
        val keys=run("signatures","Generate",protected)
        val signed=run("signatures","Sign",protected + ("content" to sample),attachment=keys.file)
        val verified=run("signatures","Verify",mapOf("content" to sample,"pem" to keys.data.text("pem")),attachment=signed.file)
        assertEquals("true",verified.data.text("valid"))
    }

    @Test fun images() {
        val cover=run("qr","Generate",mapOf("content" to sample)).file!!
        assertEquals(sample,run("qr","Read",file=cover).data.text("text"))
        assertEquals("png",run("file-inspector","Inspect",file=cover).data.text("extension"))
        assertNotNull(run("metadata","Inspect",file=cover).data["fields"])
        assertEquals("image/webp",run("converter","Convert",mapOf("format" to "webp"),cover).file!!.mime)
        val hidden=run("steganography","Hide",protected + ("message" to sample),cover).file!!
        assertEquals(sample,run("steganography","Extract",protected,hidden).data.text("text"))
    }
}
