using UnrealBuildTool;

public class OpenOMSIUE : ModuleRules
{
    public OpenOMSIUE(ReadOnlyTargetRules Target) : base(Target)
    {
        PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
        PublicDependencyModuleNames.AddRange(new string[]
        {
            "Core", "CoreUObject", "Engine", "InputCore"
        });
        PrivateDependencyModuleNames.AddRange(new string[]
        {
            "Json", "Networking", "Sockets", "ProceduralMeshComponent", "ImageWrapper", "RenderCore"
        });
    }
}
