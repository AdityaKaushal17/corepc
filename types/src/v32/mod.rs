// SPDX-License-Identifier: CC0-1.0

//! # JSON-RPC types for Bitcoin Core `v32`
//!
//! These structs are shaped for the JSON data returned by the JSON-RPC API. They use stdlib types
//! (or custom types) and where necessary implement an `into_model` function to convert the type to
//! a [`crate::model`] type of the same name. The types in this module are version specific. The
//! types in the `model` module are version nonspecific and are strongly typed using `rust-bitcoin`.
//!
//! ### Method name and implementation status
//!
//! Every JSON-RPC method supported by this version of Bitcoin Core is listed below along with the
//! type it returns and any implementation notes.
//!
//! Key to 'Returns' column:
//!
//! * version: method returns a version specific type but has no model type.
//! * version + model: method returns a version specific type and can be converted to a model type.
//! * returns foo: method returns a foo (e.g. string, boolean, or nothing).
//! * omitted: method intentionally unsupported with no plans of adding support.
//!
//! If a method has UNTESTED then there is no integration test yet for it.
//!
//! <details>
//! <summary> Methods from the == Blockchain == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | dumptxoutset                       | version + model |                                        |
//! | getbestblockhash                   | version + model |                                        |
//! | getblock                           | version + model | Includes additional 'verbose' type     |
//! | getblockchaininfo                  | version + model |                                        |
//! | getblockcount                      | version         |                                        |
//! | getblockfilter                     | version + model |                                        |
//! | getblockfrompeer                   | returns nothing |                                        |
//! | getblockhash                       | version + model |                                        |
//! | getblockheader                     | version + model | Includes additional 'verbose' type     |
//! | getblockstats                      | version + model |                                        |
//! | getchainstates                     | version + model |                                        |
//! | getchaintips                       | version + model |                                        |
//! | getchaintxstats                    | version + model |                                        |
//! | getdeploymentinfo                  | version + model |                                        |
//! | getdescriptoractivity              | version + model |                                        |
//! | getdifficulty                      | version         |                                        |
//! | getmempoolancestors                | version + model | TODO: Fields have changed since v31    |
//! | getmempoolcluster                  | version + model |                                        |
//! | getmempooldescendants              | version + model | TODO: Fields have changed since v31    |
//! | getmempoolentry                    | version + model | TODO: Fields have changed since v31    |
//! | getmempoolinfo                     | version + model | TODO: Fields have changed since v31    |
//! | getrawmempool                      | version + model | TODO: Fields have changed since v31    |
//! | gettxout                           | version + model |                                        |
//! | gettxoutproof                      | returns string  |                                        |
//! | gettxoutsetinfo                    | version + model |                                        |
//! | gettxspendingprevout               | version + model |                                        |
//! | importmempool                      | returns nothing |                                        |
//! | loadtxoutset                       | version + model | TODO: Test needs v32 assumeutxo hash   |
//! | preciousblock                      | returns nothing |                                        |
//! | pruneblockchain                    | version         |                                        |
//! | savemempool                        | version         |                                        |
//! | scanblocks                         | version + model |                                        |
//! | scantxoutset                       | version + model | API marked as experimental             |
//! | verifychain                        | version         |                                        |
//! | verifytxoutproof                   | version + model |                                        |
//! | waitforblock                       | version + model |                                        |
//! | waitforblockheight                 | version + model |                                        |
//! | waitfornewblock                    | version + model |                                        |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Control == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | getmemoryinfo                      | version         |                                        |
//! | getopenrpcinfo                     | version         | New in v32                             |
//! | getrpcinfo                         | version         |                                        |
//! | help                               | returns string  |                                        |
//! | logging                            | version         | TODO: Fields have changed since v31    |
//! | rpc.discover                       | version         | New in v32, same as getopenrpcinfo     |
//! | stop                               | returns string  |                                        |
//! | uptime                             | returns numeric |                                        |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Mining == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | getblocktemplate                   | version + model |                                        |
//! | getmininginfo                      | version + model |                                        |
//! | getnetworkhashps                   | returns numeric |                                        |
//! | getprioritisedtransactions         | version + model |                                        |
//! | prioritisetransaction              | returns boolean |                                        |
//! | submitblock                        | returns nothing | UNTESTED                               |
//! | submitheader                       | returns nothing |                                        |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Network == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | addnode                            | returns nothing |                                        |
//! | clearbanned                        | returns nothing |                                        |
//! | disconnectnode                     | returns nothing |                                        |
//! | exportasmap                        | version + model | New in v32                             |
//! | getaddednodeinfo                   | version         |                                        |
//! | getaddrmaninfo                     | version         |                                        |
//! | getconnectioncount                 | version         |                                        |
//! | getnettotals                       | version         |                                        |
//! | getnetworkinfo                     | version + model |                                        |
//! | getnodeaddresses                   | version         |                                        |
//! | getpeerinfo                        | version         |                                        |
//! | listbanned                         | version         |                                        |
//! | ping                               | returns nothing |                                        |
//! | setban                             | returns nothing |                                        |
//! | setnetworkactive                   | version         |                                        |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Rawtransactions == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | abortprivatebroadcast              | version + model |                                        |
//! | analyzepsbt                        | version + model | TODO: PSBT v2 is the default since v32 |
//! | combinepsbt                        | version + model | TODO: PSBT v2 is the default since v32 |
//! | combinerawtransaction              | version + model |                                        |
//! | converttopsbt                      | version + model | TODO: PSBT v2 is the default since v32 |
//! | createpsbt                         | version + model | TODO: PSBT v2 is the default since v32 |
//! | createrawtransaction               | version + model |                                        |
//! | decodepsbt                         | version + model | TODO: PSBT v2, Musig not modelled      |
//! | descriptorprocesspsbt              | version + model | UNTESTED                               |
//! | decoderawtransaction               | version + model |                                        |
//! | decodescript                       | version + model |                                        |
//! | finalizepsbt                       | version + model | TODO: PSBT v2 is the default since v32 |
//! | fundrawtransaction                 | version + model |                                        |
//! | getprivatebroadcastinfo            | version + model | TODO: Needs -privatebroadcast in v32   |
//! | getrawtransaction                  | version + model | TODO: Fields have changed since v31    |
//! | joinpsbts                          | version + model | TODO: PSBT v2 is the default since v32 |
//! | sendrawtransaction                 | version + model |                                        |
//! | signrawtransactionwithkey          | version + model | UNTESTED                               |
//! | submitpackage                      | version + model |                                        |
//! | testmempoolaccept                  | version + model | TODO: Fields have changed since v31    |
//! | utxoupdatepsbt                     | version + model | TODO: PSBT v2 is the default since v32 |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Signer == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | enumeratesigners                   | version         |                                        |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Util == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | createmultisig                     | version + model |                                        |
//! | deriveaddresses                    | version + model |                                        |
//! | estimatesmartfee                   | version + model |                                        |
//! | getdescriptorinfo                  | version         |                                        |
//! | getindexinfo                       | version         |                                        |
//! | signmessagewithprivkey             | version + model |                                        |
//! | validateaddress                    | version + model |                                        |
//! | verifymessage                      | version         |                                        |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Wallet == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | abandontransaction                 | returns nothing |                                        |
//! | abortrescan                        | version         |                                        |
//! | addhdkey                           | version + model | New in v32                             |
//! | backupwallet                       | returns nothing |                                        |
//! | bumpfee                            | version + model |                                        |
//! | createwallet                       | version + model |                                        |
//! | createwalletdescriptor             | version         |                                        |
//! | derivehdkey                        | version + model | New in v32                             |
//! | encryptwallet                      | version         |                                        |
//! | exportwatchonlywallet              | version         | New in v32                             |
//! | getaddressesbylabel                | version + model |                                        |
//! | getaddressinfo                     | version + model |                                        |
//! | getbalance                         | version + model |                                        |
//! | getbalances                        | version + model | TODO: Fields have changed since v31    |
//! | gethdkeys                          | version + model |                                        |
//! | getnewaddress                      | version + model |                                        |
//! | getrawchangeaddress                | version + model |                                        |
//! | getreceivedbyaddress               | version + model |                                        |
//! | getreceivedbylabel                 | version + model |                                        |
//! | gettransaction                     | version + model | TODO: Fields have changed since v31    |
//! | getwalletinfo                      | version + model |                                        |
//! | importdescriptors                  | version         |                                        |
//! | importprunedfunds                  | returns nothing |                                        |
//! | keypoolrefill                      | returns nothing |                                        |
//! | listaddressgroupings               | version + model |                                        |
//! | listdescriptors                    | version         |                                        |
//! | listlabels                         | version         |                                        |
//! | listlockunspent                    | version + model |                                        |
//! | migratewallet                      | version         | UNTESTED unchanged from v29            |
//! | psbtbumpfee                        | version + model | TODO: PSBT v2 is the default since v32 |
//! | listreceivedbyaddress              | version + model |                                        |
//! | listreceivedbylabel                | version + model |                                        |
//! | listsinceblock                     | version + model | TODO: Fields have changed since v31    |
//! | listtransactions                   | version + model | TODO: Fields have changed since v31    |
//! | listunspent                        | version + model |                                        |
//! | listwalletdir                      | version         |                                        |
//! | listwallets                        | version + model |                                        |
//! | loadwallet                         | version + model |                                        |
//! | lockunspent                        | version         |                                        |
//! | removeprunedfunds                  | returns nothing | TODO: Deprecated in v32                |
//! | rescanblockchain                   | version         |                                        |
//! | restorewallet                      | version         |                                        |
//! | send                               | version + model |                                        |
//! | sendall                            | version + model |                                        |
//! | sendmany                           | version + model |                                        |
//! | sendtoaddress                      | version + model |                                        |
//! | setlabel                           | returns nothing | UNTESTED                               |
//! | setwalletflag                      | version         |                                        |
//! | signmessage                        | version + model |                                        |
//! | signrawtransactionwithwallet       | version + model |                                        |
//! | simulaterawtransaction             | version + model |                                        |
//! | unloadwallet                       | returns nothing |                                        |
//! | walletcreatefundedpsbt             | version + model | TODO: PSBT v2 is the default since v32 |
//! | walletdisplayaddress               | version + model |                                        |
//! | walletlock                         | returns nothing |                                        |
//! | walletpassphrase                   | returns nothing |                                        |
//! | walletpassphrasechange             | returns nothing |                                        |
//! | walletprocesspsbt                  | version + model | TODO: PSBT v2 is the default since v32 |
//!
//! </details>
//!
//! <details>
//! <summary> Methods from the == Zmq == section </summary>
//!
//! | JSON-RPC Method Name               | Returns         | Notes                                  |
//! |:-----------------------------------|:---------------:|:--------------------------------------:|
//! | getzmqnotifications                | version         |                                        |
//!
//! </details>

mod control;
mod network;
mod wallet;

#[doc(inline)]
pub use self::{
    control::{
        GetOpenRpcInfo, OpenRpcInfo, OpenRpcMethod, OpenRpcParam, OpenRpcResult, RpcDiscover,
    },
    network::{ExportAsmap, GetNetworkInfo, GetNetworkInfoInvBucket},
    wallet::{AddHdKey, DeriveHdKey, DeriveHdKeyError, ExportWatchOnlyWallet},
};
#[doc(inline)]
pub use crate::{
    v17::{
        AbortRescan, AddedNode, AddedNodeAddress, AddressInformation, AddressPurpose,
        Bip125Replaceable, Bip32DerivError, BlockTemplateTransaction,
        BlockTemplateTransactionError, BumpFee, BumpFeeError, ChainTips, ChainTipsError,
        ChainTipsStatus, CombinePsbt, CombineRawTransaction, ConvertToPsbt, CreateMultisigError,
        CreatePsbt, CreateRawTransaction, DecodeRawTransaction, EncryptWallet, EstimateRawFee,
        EstimateRawFeeError, EstimateSmartFee, FinalizePsbt, FinalizePsbtError, FundRawTransaction,
        FundRawTransactionError, Generate, GenerateToAddress, GetAddedNodeInfo,
        GetAddressInfoEmbeddedError, GetAddressesByLabel, GetBalance, GetBestBlockHash,
        GetBlockCount, GetBlockHash, GetBlockStatsError, GetBlockTemplate, GetBlockTemplateError,
        GetBlockVerboseZero, GetChainTips, GetChainTxStatsError, GetConnectionCount, GetDifficulty,
        GetMemoryInfoStats, GetMempoolInfoError, GetNetTotals, GetNetworkInfoAddress,
        GetNetworkInfoError, GetNetworkInfoNetwork, GetNewAddress, GetRawChangeAddress,
        GetRawMempool, GetRawTransaction, GetRawTransactionVerbose, GetRawTransactionVerboseError,
        GetReceivedByAddress, GetTransactionDetailError, GetTxOut, GetTxOutError,
        ListAddressGroupings, ListAddressGroupingsError, ListAddressGroupingsItem, ListLabels,
        ListLockUnspent, ListLockUnspentItem, ListLockUnspentItemError, ListReceivedByAddressError,
        ListUnspentItemError, ListWallets, LockUnspent, Locked, NumericError,
        PartialSignatureError, PruneBlockchain, RawFeeDetail, RawFeeRange, RawTransactionError,
        RawTransactionInput, RawTransactionOutput, RescanBlockchain, ScanTxOutSetAbort,
        ScanTxOutSetError, ScanTxOutSetStatus, ScriptType, SendRawTransaction, SendToAddress,
        SetNetworkActive, SignFail, SignFailError, SignMessage, SignMessageWithPrivKey,
        SignRawTransaction, SignRawTransactionError, SignRawTransactionWithKey,
        SignRawTransactionWithWallet, TransactionCategory, UnknownMapError, UploadTarget,
        ValidateAddress, ValidateAddressError, VerifyChain, VerifyMessage, VerifyTxOutProof,
        WaitForBlock, WaitForBlockError, WaitForBlockHeight, WaitForBlockHeightError,
        WaitForNewBlock, WaitForNewBlockError, WalletCreateFundedPsbt, WalletCreateFundedPsbtError,
        WitnessUtxo, WitnessUtxoError,
    },
    v18::{
        ActiveCommand, AnalyzePsbt, AnalyzePsbtError, AnalyzePsbtInput, AnalyzePsbtInputMissing,
        AnalyzePsbtInputMissingError, DeriveAddresses, GetAddressInfoError, GetReceivedByLabel,
        GetZmqNotifications, JoinPsbts, JsonRpcError, ListReceivedByAddress,
        ListReceivedByAddressItem, ListReceivedByLabel, ListReceivedByLabelError,
        ListReceivedByLabelItem, UtxoUpdatePsbt,
    },
    v19::{
        Bip9SoftforkInfo, Bip9SoftforkStatistics, Bip9SoftforkStatus, GetBalancesMine,
        GetBalancesWatchOnly, GetBlockFilter, GetBlockFilterError, GetChainTxStats, GetRpcInfo,
        SetWalletFlag, Softfork, SoftforkType,
    },
    v20::GenerateToDescriptor,
    v21::{
        AddPeerAddress, GetIndexInfo, GetIndexInfoName, GetRawMempoolSequence, ImportDescriptors,
        ImportDescriptorsResult, PsbtBumpFee, PsbtBumpFeeError, Send, SendError, SendMany,
        SendManyVerbose,
    },
    v22::{
        AddConnection, Banned, EnumerateSigners, GetNodeAddresses, ListBanned, NodeAddress,
        ScriptPubKey, Signers, WalletDisplayAddress,
    },
    v23::{
        Bip9Info, Bip9Statistics, CreateMultisig, DecodeScript, DecodeScriptError,
        DecodeScriptSegwit, DeploymentInfo, GetDeploymentInfoError, RestoreWallet, SaveMempool,
    },
    v24::{
        GetMempoolAncestors, GetMempoolDescendants, GetTransactionDetail, ListUnspent,
        ListUnspentItem, MigrateWallet, SendAll, SendAllError, SimulateRawTransaction,
    },
    v25::{
        DescriptorInfo, GenerateBlock, GenerateBlockError, GetBlockStats, ListDescriptors,
        MempoolAcceptanceError, ScanBlocksAbort, ScanBlocksStartError, ScanBlocksStatus,
        TestMempoolAcceptError,
    },
    v26::{
        AddrManInfoNetwork, CreateWallet, DescriptorProcessPsbt, DescriptorProcessPsbtError,
        DumpTxOutSet, DumpTxOutSetError, GetAddrManInfo, GetBalances, GetBalancesError,
        GetTransactionError, GetTxOutSetInfo, GetTxOutSetInfoBlockInfo, GetTxOutSetInfoError,
        GetTxOutSetInfoUnspendables, LoadTxOutSet, LoadTxOutSetError, LoadWallet, ScanBlocksStart,
        UnloadWallet, WalletProcessPsbt, WalletProcessPsbtError,
    },
    v27::{GetPrioritisedTransactions, PrioritisedTransaction},
    v28::{
        CreateWalletDescriptor, GetAddressInfo, GetAddressInfoEmbedded, GetHdKeys, GetHdKeysError,
        GetRawAddrMan, GetTransaction, HdKey, HdKeyDescriptor, ListSinceBlock, ListSinceBlockError,
        ListTransactions, RawAddrManEntry, ScanTxOutSetStart, ScanTxOutSetUnspent, SubmitPackage,
        SubmitPackageError, SubmitPackageTxResult, SubmitPackageTxResultError,
        SubmitPackageTxResultFees, SubmitPackageTxResultFeesError, TransactionItem,
        TransactionItemError,
    },
    v29::{
        ActivityEntry, ChainState, DeriveAddressesMultipath, GetBlockHeader, GetBlockHeaderError,
        GetBlockHeaderVerbose, GetBlockHeaderVerboseError, GetBlockVerboseThreePrevout,
        GetBlockVerboseThreeTransaction, GetBlockVerboseTwoTransaction, GetBlockchainInfo,
        GetBlockchainInfoError, GetChainStates, GetChainStatesError, GetDescriptorActivity,
        GetDescriptorActivityError, GetDescriptorInfo, GetOrphanTxsError,
        GetOrphanTxsVerboseOneEntryError, GetOrphanTxsVerboseTwoEntryError,
        GetRawTransactionVerboseWithPrevout, MempoolAcceptance, MempoolAcceptanceFees,
        NextBlockInfo, NextBlockInfoError, RawTransactionInputWithPrevout, ReceiveActivity,
        SpendActivity, TestMempoolAccept,
    },
    v30::{
        ControlBlocksError, DecodePsbt, DecodePsbtError, GetMiningInfo, GetMiningInfoError,
        GetOrphanTxs, GetOrphanTxsVerboseOne, GetOrphanTxsVerboseOneEntry, GetOrphanTxsVerboseTwo,
        GetOrphanTxsVerboseTwoEntry, GetWalletInfoScanning, GlobalXpub, GlobalXpubError,
        LastProcessedBlock, LastProcessedBlockError, ListWalletDir, ListWalletDirWallet,
        Musig2PartialSig, Musig2ParticipantPubKeys, Musig2Pubnonce, Proprietary, PsbtInput,
        PsbtInputError, PsbtOutput, PsbtOutputError, TaprootBip32Deriv, TaprootBip32DerivsError,
        TaprootLeaf, TaprootLeafError, TaprootScript, TaprootScriptError, TaprootScriptPathSig,
        TaprootScriptPathSigError,
    },
    v31::{
        AbortPrivateBroadcast, Chunk, CoinbaseTransaction, CoinbaseTransactionError,
        ConnectionType, FeerateDiagramEntry, GetBlockVerboseOne, GetBlockVerboseOneError,
        GetBlockVerboseThree, GetBlockVerboseThreeError, GetBlockVerboseTwo,
        GetBlockVerboseTwoError, GetDeploymentInfo, GetMempoolAncestorsVerbose, GetMempoolCluster,
        GetMempoolClusterError, GetMempoolDescendantsVerbose, GetMempoolEntry,
        GetMempoolFeerateDiagram, GetMempoolFeerateDiagramError, GetMempoolInfo, GetPeerInfo,
        GetPrivateBroadcastInfo, GetRawMempoolVerbose, GetTxSpendingPrevout,
        GetTxSpendingPrevoutError, GetTxSpendingPrevoutItem, GetWalletInfo, GetWalletInfoError,
        Logging, MapMempoolEntryError, MempoolEntry, MempoolEntryError, MempoolEntryFees,
        MempoolEntryFeesError, PeerInfo, PrivateBroadcastPeer, PrivateBroadcastTransaction,
        RemovedTransaction, TransportProtocolType,
    },
};
