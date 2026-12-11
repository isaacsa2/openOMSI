#pragma once
#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "OMSIUEBridgeActor.generated.h"

class FSocket;
class UCameraComponent;
class USceneComponent;
class UProceduralMeshComponent;
class UMaterialInterface;
class UMaterialInstanceDynamic;
class UTexture2D;
class FJsonObject;

// Runtime scene comes from an installed OMSI 2 map only. No generated demo objects.
UCLASS()
class OPENOMSIUE_API AOMSIUEBridgeActor : public AActor
{
    GENERATED_BODY()
public:
    AOMSIUEBridgeActor();
    virtual void BeginPlay() override;
    virtual void Tick(float DeltaSeconds) override;
    virtual void EndPlay(const EEndPlayReason::Type EndPlayReason) override;
private:
    UPROPERTY(VisibleAnywhere, Category="OpenOMSI")
    TObjectPtr<USceneComponent> SceneRoot;
    UPROPERTY(VisibleAnywhere, Category="OpenOMSI")
    TObjectPtr<UCameraComponent> SceneCamera;
    UPROPERTY()
    TArray<TObjectPtr<UProceduralMeshComponent>> Geometry;
    UPROPERTY()
    TMap<FString, TObjectPtr<UTexture2D>> TextureCache;
    // Same OMSI diffuse file across map objects must share a material instance.
    UPROPERTY()
    TMap<FString, TObjectPtr<UMaterialInstanceDynamic>> MaterialCache;
    UPROPERTY()
    TObjectPtr<UMaterialInterface> BaseMaterial;

    FSocket* BridgeSocket = nullptr;
    uint64 LastSequence = 0;
    bool bHaveSequence = false;
    FVector3d MapAnchorMeters = FVector3d::ZeroVector;
    bool bHaveAnchor = false;
    FString ExportDirectory;

    bool LoadScene(const FString& Directory);
    bool LoadTile(const FString& Path);
    UTexture2D* LoadTexture(const FString& Path);
    void ReadCameraPacket(const FString& Data);
    FVector ToUE(const FVector3d& PositionMeters) const;
};
