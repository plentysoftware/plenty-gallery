package org.plentysoftware.gallery

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.gallery.plenty.Light
import org.plentysoftware.gallery.plenty.Recipe
import org.plentysoftware.gallery.plenty.Saver

class EditsTest {
    @Test
    fun lightSlidersStayInRange() {
        val l = Light().with("exposure", 3f).with("contrast", -4f).with("fade", -0.5f)
        assertEquals(1f, l.exposure)
        assertEquals(-1f, l.contrast)
        // fade only goes one way
        assertEquals(0f, l.fade)
        assertEquals(1f, l.get("exposure"))
        assertEquals(0f, l.get("nonsense"))
        assertEquals(l, l.with("nonsense", 1f))
    }

    @Test
    fun anUntouchedRecipeIsEmpty() {
        assertTrue(Recipe().isEmpty)
        assertTrue(Light().isNeutral)
        assertFalse(Recipe(turns = 1).isEmpty)
        assertFalse(Recipe(light = Light(warmth = 0.2f)).isEmpty)
    }
}

class SaverTest {
    @Test
    fun namesAreMadeSafe() {
        assertEquals("a_b_c.jpg", Saver.safe("a/b\\c.jpg", "x"))
        assertEquals("hidden.jpg", Saver.safe("..hidden.jpg", "x"))
        assertEquals("x", Saver.safe("   ", "x"))
        assertEquals(80, Saver.safe("y".repeat(200), "x").length)
    }

    @Test
    fun whatCountsAsAPhotoOrVideo() {
        assertEquals("image/jpeg", Saver.mimeOf("IMG_1.JPG"))
        assertEquals("video/mp4", Saver.mimeOf("clip.mp4"))
        assertTrue(Saver.isMedia("a.heic"))
        assertTrue(Saver.isMedia("a.mov"))
        assertFalse(Saver.isMedia("notes.txt"))
        assertFalse(Saver.isMedia("evil.apk"))
    }
}
