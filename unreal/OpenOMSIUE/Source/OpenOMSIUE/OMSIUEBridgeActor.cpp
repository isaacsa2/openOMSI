#include "OMSIUEBridgeActor.h"

#include "Camera/CameraComponent.h"
#include "Common/UdpSocketBuilder.h"
#include "Components/SceneComponent.h"
#include "Dom/JsonObject.h"
#include "Engine/Texture2D.h"
#include "Engine/World.h"
#include "GameFramework/PlayerController.h"
#include "HAL/FileManager.h"
#include "IImageWrapper.h"
#include "IImageWrapperModule.h"
#include "ImageUtils.h"
#include "Kismet/GameplayStatics.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Materials/MaterialInterface.h"
#include "Misc/CommandLine.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Misc/Parse.h"
#include "Modules/ModuleManager.h"
#include "ProceduralMeshComponent.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"
#include "SocketSubsystem.h"
#include "Sockets.h"

namespace
{
constexpr int32 Port = 47851;
constexpr int32 MaxPacketBytes = 4096;
constexpr double Scale = 100.0;

// OMSI coordinates: east, north, up, in metres.
// UE coordinates: forward/north, right/east, up, in centimetres.
FVector ToUEVector(const FVector3d& Value)
{
    return FVector(Value.Y * Scale, Value.X * Scale, Value.Z * Scale);
}

bool ReadTriplet(const TArray<TSharedPtr<FJsonValue>>& Data, FVector3d& Result)
{
    if (Data.Num() != 3) return false;
    double XYZ[3];
    for (int32 I = 0; I != 3; ++I)
    {
        if (!Data[I].IsValid() || !Data[I]->TryGetNumber(XYZ[I]) ||
            !FMath::IsFinite(XYZ[I]) || FMath::Abs(XYZ[I]) > 1.0e9)
        {
            return false;
        }
    }
    Result = FVector3d(XYZ[0], XYZ[1], XYZ[2]);
    return true;
}

bool ReadTriplet(const FJsonObject& Json, const TCHAR* Field, FVector3d& Result)
{
    const TArray<TSharedPtr<FJsonValue>>* Array = nullptr;
    return Json.TryGetArrayField(Field, Array) && Array != nullptr && ReadTriplet(*Array, Result);
}

bool ReadNumber(const FJsonObject& Json, const TCHAR* Field, double& Out)
{
    return Json.TryGetNumberField(Field, Out) && FMath::IsFinite(Out);
}

TSharedPtr<FJsonObject> LoadJson(const FString& Path)
{
    FString Data;
    if (!FFileHelper::LoadFileToString(Data, *Path)) return nullptr;
    TSharedPtr<FJsonObject> Json;
    auto Reader = TJsonReaderFactory<>::Create(Data);
    return FJsonSerializer::Deserialize(Reader, Json) ? Json : nullptr;
}
}

AOMSIUEBridgeActor::AOMSIUEBridgeActor()
{
    PrimaryActorTick.bCanEverTick = true;
    SceneRoot = CreateDefaultSubobject<USceneComponent>(TEXT("OMSIWorld"));
    RootComponent = SceneRoot;
    SceneCamera = CreateDefaultSubobject<UCameraComponent>(TEXT("OMSICamera"));
    SceneCamera->SetupAttachment(RootComponent);
}

void AOMSIUEBridgeActor::BeginPlay()
{
    Super::BeginPlay();
    BaseMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/Game/Materials/M_OMSITexture.M_OMSITexture"));
    if (!BaseMaterial)
    {
        UE_LOG(LogTemp, Warning, TEXT("OMSIUE: missing /Game/Materials/M_OMSITexture; run create_material.py in Unreal Editor"));
    }
    FString Directory;
    if (FParse::Value(FCommandLine::Get(), TEXT("OMSIExport="), Directory))
    {
        FPaths::NormalizeDirectoryName(Directory);
        LoadScene(Directory);
    }
    else
    {
        UE_LOG(LogTemp, Error, TEXT("OMSIUE: specify -OMSIExport=<actual-export-directory>. No synthetic scene will be generated."));
    }

    BridgeSocket = FUdpSocketBuilder(TEXT("OMSIUECamera"))
        .AsNonBlocking()
        .BoundToAddress(FIPv4Address(127, 0, 0, 1))
        .BoundToPort(Port)
        .WithReceiveBufferSize(65536);
    if (!BridgeSocket)
    {
        UE_LOG(LogTemp, Error, TEXT("OMSIUE: UDP camera port 127.0.0.1:%d unavailable"), Port);
    }
}

FVector AOMSIUEBridgeActor::ToUE(const FVector3d& Meters) const
{
    return ToUEVector(Meters - MapAnchorMeters);
}

bool AOMSIUEBridgeActor::LoadScene(const FString& Directory)
{
    ExportDirectory = Directory;
    const TSharedPtr<FJsonObject> Root = LoadJson(FPaths::Combine(Directory, TEXT("scene.json")));
    if (!Root.IsValid()) return false;
    double Version = 0;
    FString Source;
    const TArray<TSharedPtr<FJsonValue>>* Files = nullptr;
    if (!Root->TryGetNumberField(TEXT("version"), Version) || Version != 1 ||
        !Root->TryGetStringField(TEXT("source"), Source) || Source != TEXT("omsi2-installation") ||
        !Root->TryGetArrayField(TEXT("tiles"), Files) || !Files)
    {
        UE_LOG(LogTemp, Error, TEXT("OMSIUE: unsupported or invalid real-map manifest"));
        return false;
    }
    int32 Count = 0;
    for (const TSharedPtr<FJsonValue>& File : *Files)
    {
        FString Name;
        if (!File.IsValid() || !File->TryGetString(Name) ||
            !Name.StartsWith(TEXT("tile_")) || !Name.EndsWith(TEXT(".json")) ||
            Name.Contains(TEXT("..")) || Name.Contains(TEXT("/")) || Name.Contains(TEXT("\\")))
        {
            continue;
        }
        Count += LoadTile(FPaths::Combine(Directory, Name)) ? 1 : 0;
    }
    UE_LOG(LogTemp, Display, TEXT("OMSIUE: loaded %d / %d real OMSI 2 tiles"), Count, Files->Num());
    return Count > 0;
}

bool AOMSIUEBridgeActor::LoadTile(const FString& Path)
{
    const TSharedPtr<FJsonObject> Root = LoadJson(Path);
    if (!Root.IsValid()) return false;
    FVector3d OriginMeters;
    const TArray<TSharedPtr<FJsonValue>>* Parts = nullptr;
    if (!ReadTriplet(*Root, TEXT("tile_origin_m"), OriginMeters) ||
        !Root->TryGetArrayField(TEXT("parts"), Parts) || !Parts)
    {
        return false;
    }
    if (!bHaveAnchor)
    {
        MapAnchorMeters = OriginMeters;
        bHaveAnchor = true;
    }
    const FVector TilePosition = ToUE(OriginMeters);
    for (const TSharedPtr<FJsonValue>& Value : *Parts)
    {
        const TSharedPtr<FJsonObject> Part = Value.IsValid() ? Value->AsObject() : nullptr;
        if (!Part.IsValid()) continue;
        const TArray<TSharedPtr<FJsonValue>>* Positions = nullptr;
        const TArray<TSharedPtr<FJsonValue>>* NormalsJson = nullptr;
        const TArray<TSharedPtr<FJsonValue>>* UVJson = nullptr;
        const TArray<TSharedPtr<FJsonValue>>* Indices = nullptr;
        if (!Part->TryGetArrayField(TEXT("positions_m"), Positions) || !Positions ||
            !Part->TryGetArrayField(TEXT("triangles"), Indices) || !Indices ||
            !Part->TryGetArrayField(TEXT("normals"), NormalsJson) || !NormalsJson ||
            !Part->TryGetArrayField(TEXT("uv"), UVJson) || !UVJson ||
            Positions->Num() != NormalsJson->Num() || Positions->Num() != UVJson->Num() ||
            Indices->Num() % 3 != 0 || Positions->Num() > 5000000 ||
            Indices->Num() > 15000000)
        {
            continue;
        }
        TArray<FVector> Vertices;
        TArray<FVector> Normals;
        TArray<FVector2D> UVs;
        TArray<int32> Triangles;
        Vertices.Reserve(Positions->Num());
        Normals.Reserve(Positions->Num());
        UVs.Reserve(Positions->Num());
        bool bValid = true;
        for (int32 I = 0; I < Positions->Num(); ++I)
        {
            FVector3d P, N;
            if (!(*Positions)[I].IsValid() || !(*NormalsJson)[I].IsValid() || !(*UVJson)[I].IsValid() ||
                (*Positions)[I]->Type != EJson::Array || (*NormalsJson)[I]->Type != EJson::Array ||
                (*UVJson)[I]->Type != EJson::Array ||
                !ReadTriplet((*Positions)[I]->AsArray(), P) ||
                !ReadTriplet((*NormalsJson)[I]->AsArray(), N))
            {
                bValid = false;
                break;
            }
            const TArray<TSharedPtr<FJsonValue>>& UV = (*UVJson)[I]->AsArray();
            double U, V;
            if (UV.Num() != 2 || !UV[0].IsValid() || !UV[1].IsValid() ||
                !UV[0]->TryGetNumber(U) || !UV[1]->TryGetNumber(V) ||
                !FMath::IsFinite(U) || !FMath::IsFinite(V))
            {
                bValid = false;
                break;
            }
            Vertices.Add(ToUEVector(P));
            // Normals are direction vectors, not metre positions.
            Normals.Add(FVector(N.Y, N.X, N.Z).GetSafeNormal());
            UVs.Add(FVector2D(U, V));
        }
        if (!bValid) continue;
        for (const TSharedPtr<FJsonValue>& Index : *Indices)
        {
            double N;
            if (!Index.IsValid() || !Index->TryGetNumber(N) ||
                N < 0 || N >= Vertices.Num() || FMath::FloorToDouble(N) != N)
            {
                bValid = false;
                break;
            }
            Triangles.Add(static_cast<int32>(N));
        }
        if (!bValid) continue;
        // The east/north axis swap has a negative determinant, so invert winding.
        for (int32 I = 0; I < Triangles.Num(); I += 3)
        {
            Swap(Triangles[I + 1], Triangles[I + 2]);
        }
        UProceduralMeshComponent* Component = NewObject<UProceduralMeshComponent>(this);
        Component->SetupAttachment(SceneRoot);
        // Build the section before registering the component to avoid extra render-proxy rebuilds.
        Component->SetWorldLocation(TilePosition);
        Component->SetCollisionEnabled(ECollisionEnabled::NoCollision);
        Component->CreateMeshSection(0, Vertices, Triangles, Normals, UVs, TArray<FColor>(), TArray<FProcMeshTangent>(), false);
        Component->RegisterComponent();

        FString TextureFile;
        if (Part->TryGetStringField(TEXT("texture"), TextureFile) &&
            TextureFile.StartsWith(TEXT("textures/t_")) &&
            TextureFile.EndsWith(TEXT(".png")) &&
            !TextureFile.Contains(TEXT("..")))
        {
            if (TObjectPtr<UMaterialInstanceDynamic>* Cached = MaterialCache.Find(TextureFile))
            {
                Component->SetMaterial(0, Cached->Get());
            }
            else if (BaseMaterial)
            {
                if (UTexture2D* Texture = LoadTexture(FPaths::Combine(ExportDirectory, TextureFile)))
                {
                    UMaterialInstanceDynamic* Material = UMaterialInstanceDynamic::Create(BaseMaterial.Get(), this);
                    if (Material)
                    {
                        Material->SetTextureParameterValue(TEXT("OMSI_Diffuse"), Texture);
                        MaterialCache.Add(TextureFile, Material);
                        Component->SetMaterial(0, Material);
                    }
                }
            }
        }
        Geometry.Add(Component);
    }
    return true;
}

UTexture2D* AOMSIUEBridgeActor::LoadTexture(const FString& Path)
{
    if (TObjectPtr<UTexture2D>* Existing = TextureCache.Find(Path)) return Existing->Get();
    TArray64<uint8> Png;
    if (!FFileHelper::LoadFileToArray(Png, *Path)) return nullptr;
    IImageWrapperModule& Images = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
    const TSharedPtr<IImageWrapper> Decoder = Images.CreateImageWrapper(EImageFormat::PNG);
    if (!Decoder.IsValid() || !Decoder->SetCompressed(Png.GetData(), Png.Num())) return nullptr;
    const int32 W = Decoder->GetWidth();
    const int32 H = Decoder->GetHeight();
    if (W < 1 || H < 1 || W > 16384 || H > 16384 || int64(W) * int64(H) > 64 * 1024 * 1024) return nullptr;
    TArray64<uint8> Raw;
    if (!Decoder->GetRaw(ERGBFormat::BGRA, 8, Raw) || Raw.Num() != int64(W) * H * 4) return nullptr;
    UTexture2D* Tex = UTexture2D::CreateTransient(W, H, PF_B8G8R8A8);
    if (!Tex) return nullptr;
    FTexture2DMipMap& Mip = Tex->GetPlatformData()->Mips[0];
    void* Destination = Mip.BulkData.Lock(LOCK_READ_WRITE);
    FMemory::Memcpy(Destination, Raw.GetData(), Raw.Num());
    Mip.BulkData.Unlock();
    Tex->SRGB = true;
    Tex->UpdateResource();
    TextureCache.Add(Path, Tex);
    return Tex;
}

void AOMSIUEBridgeActor::ReadCameraPacket(const FString& JsonText)
{
    TSharedPtr<FJsonObject> Root;
    auto Reader = TJsonReaderFactory<>::Create(JsonText);
    if (!FJsonSerializer::Deserialize(Reader, Root) || !Root.IsValid()) return;
    double Version = 0;
    const TSharedPtr<FJsonObject>* Camera = nullptr;
    if (!Root->TryGetNumberField(TEXT("version"), Version) || Version != 1 ||
        !Root->TryGetObjectField(TEXT("camera"), Camera) || !Camera || !Camera->IsValid()) return;
    FVector3d Position;
    double Yaw, Pitch, Roll, Fov;
    if (!ReadTriplet(**Camera, TEXT("position_m"), Position) ||
        !ReadNumber(**Camera, TEXT("yaw_deg"), Yaw) ||
        !ReadNumber(**Camera, TEXT("pitch_deg"), Pitch) ||
        !ReadNumber(**Camera, TEXT("roll_deg"), Roll) ||
        !ReadNumber(**Camera, TEXT("fov_deg"), Fov)) return;
    double Sequence = 0;
    if (!ReadNumber(*Root, TEXT("sequence"), Sequence) || Sequence < 0 ||
        FMath::FloorToDouble(Sequence) != Sequence || Sequence >= 9007199254740992.0) return;
    const uint64 CurrentSequence = static_cast<uint64>(Sequence);
    if (bHaveSequence && CurrentSequence <= LastSequence) return;
    LastSequence = CurrentSequence;
    bHaveSequence = true;
    SceneCamera->SetWorldLocation(ToUE(Position));
    SceneCamera->SetWorldRotation(FRotator(Pitch, Yaw, Roll));
    SceneCamera->SetFieldOfView(FMath::Clamp(static_cast<float>(Fov), 30.0f, 130.0f));
}

void AOMSIUEBridgeActor::Tick(float DeltaSeconds)
{
    Super::Tick(DeltaSeconds);
    if (APlayerController* Player = UGameplayStatics::GetPlayerController(this, 0))
    {
        if (Player->GetViewTarget() != this) Player->SetViewTarget(this);
    }
    if (!BridgeSocket) return;
    uint32 Pending = 0;
    uint8 Data[MaxPacketBytes + 1];
    FString Latest;
    for (int32 I = 0; I < 16 && BridgeSocket->HasPendingData(Pending); ++I)
    {
        int32 Received = 0;
        TSharedRef<FInternetAddr> Sender = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
        if (!BridgeSocket->RecvFrom(Data, MaxPacketBytes, Received, *Sender) || Received <= 0) break;
        if (Pending > MaxPacketBytes) continue;
        Data[Received] = 0;
        Latest = UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(Data));
    }
    if (!Latest.IsEmpty()) ReadCameraPacket(Latest);
}

void AOMSIUEBridgeActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
{
    if (BridgeSocket)
    {
        BridgeSocket->Close();
        ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(BridgeSocket);
        BridgeSocket = nullptr;
    }
    Super::EndPlay(EndPlayReason);
}
