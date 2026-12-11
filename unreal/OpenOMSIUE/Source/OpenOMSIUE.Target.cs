using UnrealBuildTool;
using System.Collections.Generic;

public class OpenOMSIUETarget : TargetRules
{
    public OpenOMSIUETarget(TargetInfo Target) : base(Target)
    {
        Type = TargetType.Game;
        DefaultBuildSettings = BuildSettingsVersion.V5;
        ExtraModuleNames.Add("OpenOMSIUE");
    }
}
