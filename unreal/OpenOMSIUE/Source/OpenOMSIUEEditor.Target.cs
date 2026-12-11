using UnrealBuildTool;
using System.Collections.Generic;

public class OpenOMSIUEEditorTarget : TargetRules
{
    public OpenOMSIUEEditorTarget(TargetInfo Target) : base(Target)
    {
        Type = TargetType.Editor;
        DefaultBuildSettings = BuildSettingsVersion.V5;
        ExtraModuleNames.Add("OpenOMSIUE");
    }
}
