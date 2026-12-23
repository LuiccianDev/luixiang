package com.luixiang.deskdeck

import com.luixiang.deskdeck.data.model.AppLanguage
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.squareup.moshi.Moshi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

class StringResourcesParityTest {

    private val formatRegex = Regex("""%(?:[1-9]\$)?[-#+0,(]*(?:\d+)?(?:\.\d+)?[sdfoxXeEgGc%]""")

    private fun resolveResFile(relativePath: String): File {
        val direct = File(relativePath)
        if (direct.exists()) return direct
        val fromModule = File("app/$relativePath")
        if (fromModule.exists()) return fromModule
        error("Could not locate resource file: $relativePath (cwd=${File(".").absolutePath})")
    }

    private fun parseStringsXml(file: File): LinkedHashMap<String, String> {
        val doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(file)
        doc.documentElement.normalize()
        val nodes = doc.getElementsByTagName("string")
        val map = LinkedHashMap<String, String>()
        for (i in 0 until nodes.length) {
            val el = nodes.item(i) as Element
            val name = el.getAttribute("name")
            val text = el.textContent ?: ""
            assertTrue("Duplicate key '$name' in ${file.path}", !map.containsKey(name))
            assertTrue("Empty value for '$name' in ${file.path}", text.isNotBlank())
            map[name] = text
        }
        return map
    }

    private fun extractFormatSpecifiers(value: String): List<String> {
        return formatRegex.findAll(value)
            .map { it.value }
            .filter { it != "%%" }
            .sorted()
            .toList()
    }

    @Test
    fun englishAndSpanishStringResources_haveExactOneToOneKeyAndFormatParity() {
        val enFile = resolveResFile("src/main/res/values/strings.xml")
        val esFile = resolveResFile("src/main/res/values-es/strings.xml")

        val enMap = parseStringsXml(enFile)
        val esMap = parseStringsXml(esFile)

        val missingInEs = enMap.keys - esMap.keys
        val extraInEs = esMap.keys - enMap.keys

        assertTrue("Keys missing in values-es/strings.xml: $missingInEs", missingInEs.isEmpty())
        assertTrue("Extra keys in values-es/strings.xml: $extraInEs", extraInEs.isEmpty())
        assertEquals("Key counts must match", enMap.size, esMap.size)

        enMap.forEach { (key, enValue) ->
            val esValue = esMap.getValue(key)
            val enSpecs = extractFormatSpecifiers(enValue)
            val esSpecs = extractFormatSpecifiers(esValue)
            assertEquals(
                "Format specifier mismatch for '$key': EN=$enSpecs vs ES=$esSpecs",
                enSpecs,
                esSpecs
            )
        }
    }

    @Test
    fun bridgeConfigMoshiAdapter_defaultsLanguageToSystemWhenMissingInLegacyJson() {
        val legacyJson = """
            {
              "host": "192.168.1.42",
              "port": 8765,
              "mode": "USB_ADB",
              "pcName": "LUIXIANG-PC",
              "autoReconnect": true,
              "keepScreenOn": true,
              "landscapeLock": false,
              "cityName": "Tallinn",
              "themeMode": "DARK"
            }
        """.trimIndent()

        val moshi = Moshi.Builder().build()
        val adapter = moshi.adapter(BridgeConfig::class.java)
        val parsed = adapter.fromJson(legacyJson)

        assertNotNull(parsed)
        assertEquals(AppLanguage.SYSTEM, parsed!!.language)
        assertEquals("192.168.1.42", parsed.host)
    }
}
