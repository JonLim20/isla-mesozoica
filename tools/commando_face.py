"""The commando's face beside what he says in the Poacher's Tale: the head of the first man on Jon's sheet of them."""
from PIL import Image

sheet = Image.open("assets/sprites/source/commando.png").convert("RGBA")
sheet.crop((106, 92, 178, 164)).resize((216, 216), Image.LANCZOS).save("assets/sprites/commando_face.png", optimize=True)
