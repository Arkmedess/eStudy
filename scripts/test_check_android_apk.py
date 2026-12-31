"""Testes da conferência dos APKs."""

import unittest

from check_android_apk import leaked_home, problems_in

GOOD = """package: name='io.github.arkmedess.estudy' versionCode='3300' versionName='0.13.0'
minSdkVersion:'24'
uses-permission: name='io.github.arkmedess.estudy.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'
"""
LIBRARIES = ["lib/arm64-v8a/libestudy_bridge.so", "lib/arm64-v8a/libflutter.so"]


class CheckAndroidApkTest(unittest.TestCase):
    """Cada erro precisa aparecer pelo nome."""

    def test_a_correct_package_has_no_problems(self) -> None:
        self.assertEqual(problems_in(GOOD, LIBRARIES, "arm64-v8a"), [])

    def test_permission_outside_the_list_is_reported(self) -> None:
        text = GOOD + "uses-permission: name='android.permission.INTERNET'\n"
        self.assertEqual(problems_in(text, LIBRARIES, "arm64-v8a"), [])
        text += "uses-permission: name='android.permission.READ_CONTACTS'\n"
        self.assertIn("android.permission.READ_CONTACTS", problems_in(text, LIBRARIES, "arm64-v8a")[0])

    def test_wrong_minimum_id_and_debug_are_reported(self) -> None:
        text = GOOD.replace("'24'", "'26'").replace("estudy'", "outro'") + "application-debuggable\n"
        self.assertEqual(len(problems_in(text, LIBRARIES, "arm64-v8a")), 3)

    def test_missing_core_and_other_processors_are_reported(self) -> None:
        libraries = ["lib/arm64-v8a/libflutter.so", "lib/x86_64/libflutter.so"]
        self.assertEqual(len(problems_in(GOOD, libraries, "arm64-v8a")), 2)

    def test_the_home_folder_of_the_builder_is_noticed(self) -> None:
        self.assertTrue(leaked_home(b"\0/home/ana/.cargo/lib.rs", "/home/ana"))
        self.assertFalse(leaked_home(b"\0/estudy/.cargo/lib.rs", "/home/ana"))


if __name__ == "__main__":
    unittest.main()
