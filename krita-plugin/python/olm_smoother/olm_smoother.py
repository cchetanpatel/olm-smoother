
import ctypes

from krita import Krita, Extension
from pathlib import Path
from PyQt5.QtCore import Qt, QSettings
from PyQt5.QtGui import QColor
from PyQt5.QtWidgets import (
    QDialog,
    QVBoxLayout,
    QFormLayout,
    QSlider,
    QLabel,
    QHBoxLayout,
    QDialogButtonBox,
    QMessageBox,
    QCheckBox,
    QPushButton,
    QColorDialog,
)


class SliderControl:

    def __init__(self, minimum, maximum, value):
        self.slider = QSlider(Qt.Horizontal)
        self.slider.setRange(minimum, maximum)
        self.slider.setValue(value)

        self.label = QLabel(str(value))
        self.label.setMinimumWidth(35)
        self.label.setAlignment(Qt.AlignRight | Qt.AlignVCenter)

        self.slider.valueChanged.connect(
            lambda v: self.label.setText(str(v))
        )

        self.widget = QHBoxLayout()
        self.widget.addWidget(self.slider)
        self.widget.addWidget(self.label)

    def value(self):
        return self.slider.value()


class SmootherDialog(QDialog):

    def __init__(self, parent=None):
        super().__init__(parent)

        self.setWindowTitle("OLM Smoother")
        self.setMinimumWidth(400)

        self.settings = QSettings(
            "OLM",
            "OLM Smoother"
        )

        # Restore previous settings.
        smoothness = self.settings.value(
            "smoothness", 100, type=int
        )
        extra = self.settings.value(
            "extra", 0, type=int
        )
        smooth_range = self.settings.value(
            "range", 2, type=int
        )

        key_enabled = self.settings.value(
            "key_enabled", False, type=bool
        )
        key_invert = self.settings.value(
            "key_invert", False, type=bool
        )

        saved_colour = self.settings.value(
            "key_color", "#ffffff"
        )

        self.key_color = QColor(saved_colour)

        if not self.key_color.isValid():
            self.key_color = QColor(255, 255, 255)

        layout = QVBoxLayout(self)
        form = QFormLayout()

        # Main controls
        self.smoothness = SliderControl(
            0, 100, smoothness
        )

        self.extra = SliderControl(
            0, 100, extra
        )

        self.range = SliderControl(
            0, 100, smooth_range
        )

        form.addRow("Smoothness:", self.smoothness.widget)
        form.addRow("Extra Smooth:", self.extra.widget)
        form.addRow("Smooth Range:", self.range.widget)

        layout.addLayout(form)

        # Colour key section
        layout.addWidget(QLabel("Colour Key"))

        self.key_enabled = QCheckBox("Enable Colour Key")
        self.key_enabled.setChecked(key_enabled)

        layout.addWidget(self.key_enabled)

        colour_layout = QHBoxLayout()

        self.colour_button = QPushButton("Choose Colour")
        self.colour_button.clicked.connect(self.choose_colour)

        self.colour_preview = QLabel()
        self.colour_preview.setFixedSize(40, 24)

        self.update_colour_preview()

        colour_layout.addWidget(self.colour_button)
        colour_layout.addWidget(self.colour_preview)
        colour_layout.addStretch()

        layout.addLayout(colour_layout)

        self.key_invert = QCheckBox("Invert Colour Key")
        self.key_invert.setChecked(key_invert)

        layout.addWidget(self.key_invert)

        # Dialog buttons
        buttons = QDialogButtonBox(
            QDialogButtonBox.Apply | QDialogButtonBox.Cancel
        )

        buttons.button(QDialogButtonBox.Apply).clicked.connect(
            self.accept
        )

        buttons.rejected.connect(self.reject)

        layout.addWidget(buttons)

    def choose_colour(self):
        colour = QColorDialog.getColor(
            self.key_color,
            self,
            "Choose Key Colour"
        )

        if colour.isValid():
            self.key_color = colour
            self.update_colour_preview()

    def update_colour_preview(self):
        self.colour_preview.setStyleSheet(
            "background-color: {}; border: 1px solid #777;".format(
                self.key_color.name()
            )
        )

    def parameters(self):
        return {
            "smoothness": self.smoothness.value() / 100.0,
            "extra": self.extra.value() / 100.0,
            "range": self.range.value() / 100.0,
            "key_enabled": self.key_enabled.isChecked(),
            "key_color": [
                self.key_color.redF(),
                self.key_color.greenF(),
                self.key_color.blueF(),
            ],
            "key_invert": self.key_invert.isChecked(),
        }

    def save_settings(self):
        self.settings.setValue(
            "smoothness", self.smoothness.value()
        )

        self.settings.setValue(
            "extra", self.extra.value()
        )

        self.settings.setValue(
            "range", self.range.value()
        )

        self.settings.setValue(
            "key_enabled", self.key_enabled.isChecked()
        )

        self.settings.setValue(
            "key_invert", self.key_invert.isChecked()
        )

        self.settings.setValue(
            "key_color", self.key_color.name()
        )

        self.settings.sync()


class OlmTestExtension(Extension):

    def __init__(self, parent):
        super().__init__(parent)

    def setup(self):
        pass

    def createActions(self, window):
        action = window.createAction(
            "olm_rust_test",
            "OLM Smoother",
            "tools"
        )
        action.triggered.connect(self.run_test)

    def run_test(self):
        try:
            doc = Krita.instance().activeDocument()

            if doc is None:
                raise RuntimeError("No active document")

            dialog = SmootherDialog()

            if dialog.exec_() != QDialog.Accepted:
                return

            params = dialog.parameters()

            # Save settings after Apply.
            dialog.save_settings()

            width = doc.width()
            height = doc.height()

            # Read flattened document image.
            data = doc.pixelData(
                0,
                0,
                width,
                height
            )

            buffer = ctypes.create_string_buffer(
                bytes(data),
                len(data)
            )

            dll_path = (
                Path(__file__).resolve().parent
                / "olm_smoother.dll"
            )

            lib = ctypes.CDLL(dll_path)
            smooth = lib.olm_smooth_bgra

            smooth.argtypes = [
                ctypes.POINTER(ctypes.c_uint8),
                ctypes.c_size_t,
                ctypes.c_size_t,
                ctypes.c_uint8,
                ctypes.c_float,
                ctypes.c_float,
                ctypes.c_float,
                ctypes.c_uint8,
                ctypes.POINTER(ctypes.c_float),
                ctypes.c_uint8,
                ctypes.c_uint8,
                ctypes.c_float,
                ctypes.POINTER(ctypes.c_float),
                ctypes.c_size_t,
            ]

            smooth.restype = ctypes.c_int32

            key_color = (ctypes.c_float * 3)(
                *params["key_color"]
            )

            gamma_colors = (ctypes.c_float * 1)()

            result_code = smooth(
                ctypes.cast(
                    buffer,
                    ctypes.POINTER(ctypes.c_uint8)
                ),
                width,
                height,
                1,                              # v2 Linear
                params["smoothness"],
                params["extra"],
                params["range"],
                int(params["key_enabled"]),
                key_color,
                int(params["key_invert"]),
                0,                              # Gamma disabled
                2.4,                            # Default gamma
                gamma_colors,
                0                               # No gamma colours
            )

            if result_code != 0:
                raise RuntimeError(
                    f"Rust processing failed: {result_code}"
                )

            result = doc.createNode(
                "OLM Smoother",
                "paintlayer"
            )

            doc.rootNode().addChildNode(result, None)

            result.setPixelData(
                buffer.raw[:len(data)],
                0,
                0,
                width,
                height
            )

            doc.refreshProjection()

        except Exception as e:
            QMessageBox.critical(
                None,
                "OLM Smoother Error",
                str(e)
            )


Krita.instance().addExtension(
    OlmTestExtension(Krita.instance())
)
