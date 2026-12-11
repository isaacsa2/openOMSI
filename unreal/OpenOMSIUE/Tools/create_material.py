# Run inside Unreal Editor: Tools > Execute Python Script (or -ExecutePythonScript=...).
# Creates a reusable material shader, NOT a fictional map or object.
import unreal

PATH = "/Game/Materials"
NAME = "M_OMSITexture"
asset_tools = unreal.AssetToolsHelpers.get_asset_tools()
existing = unreal.EditorAssetLibrary.load_asset(PATH + "/" + NAME)
material = existing or asset_tools.create_asset(NAME, PATH, unreal.Material, unreal.MaterialFactoryNew())
if not material:
    raise RuntimeError("Could not create OMSI material")
if not existing:
    param = unreal.MaterialEditingLibrary.create_material_expression(
        material, unreal.MaterialExpressionTextureSampleParameter2D, -300, 0)
    param.set_editor_property("parameter_name", "OMSI_Diffuse")
    param.set_editor_property("texture", unreal.load_asset("/Engine/EngineResources/WhiteSquareTexture"))
    unreal.MaterialEditingLibrary.connect_material_property(
        param, "RGB", unreal.MaterialProperty.MP_BASE_COLOR)
    unreal.MaterialEditingLibrary.recompile_material(material)
unreal.EditorAssetLibrary.save_loaded_asset(material)
print("OMSI material created:", material.get_path_name())
