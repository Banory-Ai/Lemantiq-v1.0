from PIL import Image
import sys
import os

png_path = sys.argv[1]
ico_path = sys.argv[2]

img = Image.open(png_path)
icon_sizes = [(16,16), (32, 32), (48, 48), (64,64)]
img.save(ico_path, sizes=icon_sizes)
print("Saved to", ico_path)
