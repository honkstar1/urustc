# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.961345 | 5.082442 | 5.079029 | 0.002787 | 0.002896 | 0.002693 |
| any_completion_executor_select.test | RUN | 0.976439 | 5.133117 | 5.411120 | 0.002898 | 0.002718 | 0.002750 |
| any_completion_handler.test | RUN | 0.968445 | 4.557919 | 4.770986 | 0.001740 | 0.002174 | 0.002237 |
| any_completion_handler_select.test | RUN | 0.998041 | 4.541125 | 5.244080 | 0.002153 | 0.002448 | 0.002234 |
| any_io_executor.test | RUN | 0.961511 | 5.421656 | 5.434680 | 0.002429 | 0.002784 | 0.002932 |
| any_io_executor_select.test | RUN | 0.999268 | 5.280506 | 5.893993 | 0.002333 | 0.002887 | 0.002565 |
| append.test | RUN | 0.827156 | 4.244174 | 4.101248 | 0.002019 | 0.002092 | 0.002042 |
| append_select.test | RUN | 0.813178 | 4.344650 | 4.370097 | 0.002098 | 0.002302 | 0.002100 |
| as_tuple.test | RUN | 1.052178 | 5.192289 | 5.895799 | 0.002106 | 0.002324 | 0.002066 |
| as_tuple_select.test | RUN | 1.069939 | 5.205845 | 5.778291 | 0.002040 | 0.002102 | 0.001910 |
| associated_allocator.test | LINK | 0.226293 | 0.452513 | 0.655754 | — | — | — |
| associated_allocator_select.test | LINK | 0.234886 | 0.459059 | 0.680679 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.249957 | 0.505811 | 0.727862 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.253666 | 0.504412 | 0.715306 | — | — | — |
| associated_executor.test | LINK | 0.358471 | 0.889896 | 1.204721 | — | — | — |
| associated_executor_select.test | LINK | 0.361417 | 0.889273 | 1.206184 | — | — | — |
| associated_immediate_executor.test | LINK | 0.332766 | 0.807401 | 1.099953 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.333981 | 0.820266 | 1.064329 | — | — | — |
| associator.test | LINK | 0.187634 | 0.405397 | 0.573539 | — | — | — |
| associator_select.test | LINK | 0.188995 | 0.393050 | 0.587915 | — | — | — |
| awaitable.test | LINK | 0.188302 | 0.401839 | 0.573753 | — | — | — |
| awaitable_select.test | LINK | 0.195301 | 0.390776 | 0.546848 | — | — | — |
| basic_datagram_socket.test | LINK | 0.562035 | 1.183460 | 2.226636 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.571756 | 1.222628 | 2.310924 | — | — | — |
| basic_deadline_timer.test | LINK | 0.668886 | 1.444333 | 2.530827 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.675705 | 1.463151 | 2.610279 | — | — | — |
| basic_file.test | LINK | 0.181975 | 0.405550 | 0.579608 | — | — | — |
| basic_file_select.test | LINK | 0.183029 | 0.399725 | 0.560721 | — | — | — |
| basic_random_access_file.test | LINK | 0.185149 | 0.391233 | 0.538001 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.181945 | 0.393945 | 0.540050 | — | — | — |
| basic_raw_socket.test | LINK | 0.554119 | 1.210121 | 2.230733 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.572151 | 1.239069 | 2.319806 | — | — | — |
| basic_readable_pipe.test | LINK | 0.544980 | 1.155672 | 1.930476 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.567673 | 1.218679 | 2.405997 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.565975 | 1.216717 | 2.296009 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.577436 | 1.250622 | 2.271622 | — | — | — |
| basic_signal_set.test | LINK | 0.523207 | 1.119364 | 1.654389 | — | — | — |
| basic_signal_set_select.test | LINK | 0.547245 | 1.193041 | 2.124111 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.558438 | 1.215876 | 2.206621 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.577160 | 1.257485 | 2.277689 | — | — | — |
| basic_stream_file.test | LINK | 0.186348 | 0.382759 | 0.608158 | — | — | — |
| basic_stream_file_select.test | LINK | 0.190236 | 0.388194 | 0.596715 | — | — | — |
| basic_stream_socket.test | LINK | 0.571636 | 1.168223 | 2.276663 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.569029 | 1.236394 | 2.250888 | — | — | — |
| basic_streambuf.test | LINK | 0.287855 | 0.577705 | 0.875518 | — | — | — |
| basic_streambuf_select.test | LINK | 0.303313 | 0.579622 | 0.879084 | — | — | — |
| basic_waitable_timer.test | LINK | 0.533883 | 1.147538 | 2.119550 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.543842 | 1.197466 | 2.178306 | — | — | — |
| basic_writable_pipe.test | LINK | 0.545081 | 1.165641 | 1.894112 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.558243 | 1.266791 | 2.374946 | — | — | — |
| bind_allocator.test | RUN | 0.881775 | 4.315275 | 4.725849 | 0.002176 | 0.002599 | 0.002636 |
| bind_allocator_select.test | RUN | 0.892870 | 4.272655 | 4.649989 | 0.001885 | 0.002386 | 0.002086 |
| bind_cancellation_slot.test | RUN | 0.885502 | 4.264156 | 4.716350 | 0.001534 | 0.001488 | 0.001541 |
| bind_cancellation_slot_select.test | RUN | 0.919788 | 4.339910 | 4.476487 | 0.001521 | 0.001564 | 0.001475 |
| bind_executor.test | RUN | 0.552079 | 2.926981 | 2.693460 | 0.002220 | 0.002886 | 0.002488 |
| bind_executor_select.test | RUN | 0.570672 | 3.031867 | 2.815108 | 0.002098 | 0.002196 | 0.002479 |
| bind_immediate_executor.test | RUN | 0.420380 | 2.615092 | 1.765122 | 0.001534 | 0.001697 | 0.001409 |
| bind_immediate_executor_select.test | RUN | 0.439030 | 2.511932 | 2.086285 | 0.001556 | 0.001644 | 0.001451 |
| buffer.test | RUN | 0.280034 | 1.030927 | 1.114470 | 0.001425 | 0.001569 | 0.001376 |
| buffer_select.test | RUN | 0.285520 | 1.023247 | 1.106204 | 0.001461 | 0.001444 | 0.001361 |
| buffer_registration.test | LINK | 0.205567 | 0.515019 | 0.638952 | — | — | — |
| buffer_registration_select.test | LINK | 0.210877 | 0.516548 | 0.654794 | — | — | — |
| buffered_read_stream.test | RUN | 0.928849 | 6.735746 | 6.824747 | 0.001888 | 0.002596 | 0.002834 |
| buffered_read_stream_select.test | RUN | 0.950988 | 6.942369 | 7.260503 | 0.001862 | 0.002610 | 0.002661 |
| buffered_stream.test | RUN | 1.786086 | 10.005320 | 10.872184 | 0.002476 | 0.002598 | 0.002733 |
| buffered_stream_select.test | RUN | 1.907297 | 10.158115 | 10.458289 | 0.002320 | 0.002714 | 0.002860 |
| buffered_write_stream.test | RUN | 1.713000 | 8.757870 | 9.589922 | 0.002631 | 0.002718 | 0.002606 |
| buffered_write_stream_select.test | RUN | 1.727910 | 8.863622 | 9.152929 | 0.002502 | 0.002683 | 0.002745 |
| buffers_iterator.test | RUN | 0.447863 | 0.898484 | 1.642226 | 0.002116 | 0.001957 | 0.001939 |
| buffers_iterator_select.test | RUN | 0.454600 | 0.884628 | 1.616905 | 0.002137 | 0.002006 | 0.002081 |
| cancel_after.test | RUN | 1.307766 | 6.858604 | 7.264153 | 0.003955 | 0.004368 | 0.004594 |
| cancel_after_select.test | RUN | 1.377771 | 6.836750 | 7.236448 | 0.003686 | 0.003948 | 0.004438 |
| cancel_at.test | RUN | 1.297880 | 5.589177 | 6.248063 | 0.003454 | 0.003830 | 0.003927 |
| cancel_at_select.test | RUN | 1.167699 | 5.462678 | 6.130201 | 0.003188 | 0.003710 | 0.003505 |
| cancellation_signal.test | LINK | 0.149998 | 0.307530 | 0.425945 | — | — | — |
| cancellation_signal_select.test | LINK | 0.152235 | 0.311030 | 0.443106 | — | — | — |
| cancellation_state.test | LINK | 0.180941 | 0.318168 | 0.430741 | — | — | — |
| cancellation_state_select.test | LINK | 0.245862 | 0.311989 | 0.436977 | — | — | — |
| cancellation_type.test | LINK | 0.181578 | 0.247113 | 0.340706 | — | — | — |
| cancellation_type_select.test | LINK | 0.193377 | 0.241315 | 0.423576 | — | — | — |
| co_composed.test | RUN | 0.181567 | 0.244539 | 0.462410 | 0.002065 | 0.001357 | 0.001942 |
| co_composed_select.test | RUN | 0.186427 | 0.243028 | 0.559300 | 0.001758 | 0.001593 | 0.002078 |
| co_spawn.test | LINK | 0.180220 | 0.248197 | 0.549243 | — | — | — |
| co_spawn_select.test | LINK | 0.190839 | 0.250198 | 0.530310 | — | — | — |
| completion_condition.test | LINK | 0.241358 | 0.380413 | 0.793628 | — | — | — |
| completion_condition_select.test | LINK | 0.242927 | 0.537742 | 0.760562 | — | — | — |
| compose.test | RUN | 1.075614 | 5.251647 | 5.979873 | 0.002496 | 0.002469 | 0.002308 |
| compose_select.test | RUN | 1.122731 | 5.295743 | 5.927459 | 0.002363 | 0.002208 | 0.002105 |
| composed.test | RUN | 1.090560 | 5.320289 | 5.832338 | 0.002172 | 0.002186 | 0.002234 |
| composed_select.test | RUN | 1.028744 | 5.187630 | 5.695285 | 0.002084 | 0.002006 | 0.002001 |
| config.test | RUN | 0.540692 | 3.432825 | 2.552577 | 0.002248 | 0.002386 | 0.002246 |
| config_select.test | RUN | 0.573997 | 3.741472 | 3.047585 | 0.002146 | 0.002045 | 0.002118 |
| connect.test | LINK | 1.908858 | 11.461301 | 12.156531 | — | — | — |
| connect_select.test | LINK | 1.889817 | 11.475784 | 12.202197 | — | — | — |
| connect_pipe.test | RUN | 0.928897 | 4.323442 | 4.628758 | 0.002024 | 0.002187 | 0.002279 |
| connect_pipe_select.test | RUN | 0.957516 | 4.483790 | 5.016018 | 0.002099 | 0.002233 | 0.002240 |
| consign.test | RUN | 0.814783 | 4.138000 | 4.381082 | 0.002040 | 0.002014 | 0.002336 |
| consign_select.test | RUN | 0.840312 | 4.249471 | 4.270462 | 0.002172 | 0.002114 | 0.001816 |
| coroutine.test | LINK | 0.195469 | 0.455117 | 0.598389 | — | — | — |
| coroutine_select.test | LINK | 0.197302 | 0.437782 | 0.650983 | — | — | — |
| deadline_timer.test | RUN | 1.174630 | 5.443879 | 5.900814 | 0.003778 | 0.003454 | 0.003879 |
| deadline_timer_select.test | RUN | 1.186273 | 5.398198 | 5.980805 | 0.003432 | 0.003266 | 0.003262 |
| deferred.test | RUN | 0.212990 | 0.417930 | 0.668810 | 0.002082 | 0.001967 | 0.002113 |
| deferred_select.test | RUN | 0.223262 | 0.432872 | 0.653337 | 0.002011 | 0.002184 | 0.002068 |
| detached.test | LINK | 0.234160 | 0.475581 | 0.736867 | — | — | — |
| detached_select.test | LINK | 0.234936 | 0.483196 | 0.731043 | — | — | — |
| disposition.test | RUN | 0.246412 | 1.098036 | 1.278518 | 0.001498 | 0.002136 | 0.002230 |
| disposition_select.test | RUN | 0.197114 | 1.083832 | 1.265858 | 0.001596 | 0.002216 | 0.002154 |
| error.test | RUN | 0.186239 | 1.043179 | 1.118648 | 0.001448 | 0.002127 | 0.002095 |
| error_select.test | RUN | 0.184500 | 1.034200 | 1.106914 | 0.001485 | 0.002270 | 0.002154 |
| file_base.test | LINK | 0.225595 | 0.871168 | 1.186290 | — | — | — |
| file_base_select.test | LINK | 0.226376 | 0.790838 | 1.060768 | — | — | — |
| fwd_first.test | LINK | 0.519168 | 1.254599 | 2.081175 | — | — | — |
| fwd_last.test | LINK | 0.511355 | 1.183341 | 2.069341 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.203794 | 0.485248 | 0.769035 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.198838 | 0.482603 | 0.761104 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.802571 | 4.017735 | 3.818560 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.786980 | 4.188385 | 3.806338 | — | — | — |
| generic_raw_protocol.test | LINK | 0.803306 | 4.036365 | 3.932833 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.786824 | 4.180848 | 3.923831 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.694196 | 3.440731 | 3.265656 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.686422 | 3.513448 | 3.255485 | — | — | — |
| generic_stream_protocol.test | LINK | 0.735611 | 3.696578 | 3.587001 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.729178 | 3.794079 | 3.684037 | — | — | — |
| high_resolution_timer.test | LINK | 0.322054 | 0.723188 | 1.164036 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.329979 | 0.746377 | 1.241414 | — | — | — |
| immediate.test | LINK | 0.224382 | 0.550248 | 0.748848 | — | — | — |
| immediate_select.test | LINK | 0.226290 | 0.553324 | 0.749290 | — | — | — |
| inline_executor.test | RUN | 0.276629 | 0.840386 | 1.097787 | 0.001572 | 0.001497 | 0.001577 |
| inline_executor_select.test | RUN | 0.274699 | 0.849678 | 1.099581 | 0.001445 | 0.001444 | 0.001632 |
| inline_or_executor.test | RUN | 0.459734 | 2.414699 | 2.011046 | 0.001684 | 0.001591 | 0.001537 |
| inline_or_executor_select.test | RUN | 0.463629 | 2.509851 | 2.243713 | 0.001456 | 0.001522 | 0.002189 |
| io_context.test | RUN | 0.656478 | 3.658717 | 3.475271 | 0.002509 | 0.002488 | 0.002579 |
| io_context_select.test | RUN | 0.678041 | 3.601044 | 3.483689 | 0.002347 | 0.002276 | 0.002296 |
| io_context_strand.test | RUN | 0.606103 | 4.301728 | 3.877900 | 0.002596 | 0.003152 | 0.003006 |
| io_context_strand_select.test | RUN | 0.614241 | 4.609522 | 3.677026 | 0.002082 | 0.002486 | 0.003095 |
| ip_address.test | LINK | 0.230364 | 1.186079 | 1.683987 | — | — | — |
| ip_address_select.test | LINK | 0.231549 | 1.183730 | 1.624032 | — | — | — |
| ip_address_v4.test | LINK | 0.233861 | 1.289007 | 1.156042 | — | — | — |
| ip_address_v4_select.test | LINK | 0.243698 | 1.266664 | 1.006040 | — | — | — |
| ip_address_v6.test | LINK | 0.283186 | 1.629594 | 1.221674 | — | — | — |
| ip_address_v6_select.test | LINK | 0.281664 | 1.347220 | 1.197753 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.215357 | 0.521549 | 0.806466 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.212227 | 0.518181 | 0.776667 | — | — | — |
| ip_basic_resolver.test | LINK | 0.322885 | 0.756051 | 1.192510 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.339968 | 0.768493 | 1.225817 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.115047 | 0.251074 | 0.346113 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.116618 | 0.246336 | 0.349346 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.209433 | 0.522801 | 0.788301 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.208995 | 0.526357 | 0.796437 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.198184 | 0.520067 | 0.780896 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.193514 | 0.487476 | 0.753124 | — | — | — |
| ip_host_name.test | RUN | 0.210148 | 0.650311 | 0.828727 | 0.001429 | 0.001499 | 0.001835 |
| ip_host_name_select.test | RUN | 0.207939 | 0.647908 | 1.058825 | 0.001405 | 0.001525 | 0.002144 |
| ip_icmp.test | RUN | 0.972581 | 7.310803 | 8.497508 | 0.001548 | 0.002058 | 0.002124 |
| ip_icmp_select.test | RUN | 0.957681 | 7.433902 | 8.223727 | 0.001492 | 0.001945 | 0.002062 |
| ip_multicast.test | RUN | 0.584610 | 4.450429 | 5.050271 | 0.001879 | 0.002369 | 0.002461 |
| ip_multicast_select.test | RUN | 0.612237 | 4.449331 | 5.054419 | 0.001578 | 0.002110 | 0.002256 |
| ip_resolver_query_base.test | LINK | 0.135776 | 0.422036 | 0.630918 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.136314 | 0.434237 | 0.595166 | — | — | — |
| ip_tcp.test | RUN | 1.451415 | 13.039932 | 12.648311 | 0.002284 | 0.003215 | 0.002924 |
| ip_tcp_select.test | RUN | 1.421827 | 13.533374 | 12.428335 | 0.002000 | 0.002664 | 0.003429 |
| ip_udp.test | RUN | 1.060775 | 9.274746 | 8.784410 | 0.001943 | 0.002342 | 0.002148 |
| ip_udp_select.test | RUN | 1.035850 | 9.485467 | 8.548403 | 0.001529 | 0.002387 | 0.002222 |
| ip_unicast.test | RUN | 0.611808 | 4.070282 | 4.467311 | 0.002058 | 0.002019 | 0.002386 |
| ip_unicast_select.test | RUN | 0.668420 | 4.204656 | 4.371454 | 0.002096 | 0.002240 | 0.002060 |
| ip_v6_only.test | RUN | 0.861127 | 4.321529 | 4.594751 | 0.002213 | 0.002290 | 0.002268 |
| ip_v6_only_select.test | RUN | 0.892206 | 4.405673 | 4.483518 | 0.001956 | 0.002069 | 0.002212 |
| is_read_buffered.test | RUN | 0.657978 | 1.379331 | 2.513126 | 0.002130 | 0.002250 | 0.002104 |
| is_read_buffered_select.test | RUN | 0.646619 | 1.465189 | 2.605422 | 0.001902 | 0.002192 | 0.002040 |
| is_write_buffered.test | RUN | 0.636729 | 1.439587 | 2.568869 | 0.001728 | 0.002185 | 0.002087 |
| is_write_buffered_select.test | RUN | 0.619661 | 1.398335 | 2.611564 | 0.001946 | 0.002084 | 0.002114 |
| local_basic_endpoint.test | LINK | 0.342288 | 0.765333 | 1.466800 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.336315 | 0.750687 | 1.451737 | — | — | — |
| local_connect_pair.test | LINK | 0.809960 | 4.165408 | 4.210639 | — | — | — |
| local_connect_pair_select.test | LINK | 0.824410 | 4.177369 | 4.227693 | — | — | — |
| local_datagram_protocol.test | LINK | 1.075542 | 5.400527 | 5.712702 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.087776 | 5.477256 | 5.630230 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.100449 | 5.324076 | 5.636774 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.108461 | 5.387481 | 5.668418 | — | — | — |
| local_stream_protocol.test | LINK | 1.030903 | 5.082410 | 5.404746 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.041101 | 5.100411 | 5.452083 | — | — | — |
| placeholders.test | LINK | 0.200223 | 0.414571 | 0.629041 | — | — | — |
| placeholders_select.test | LINK | 0.205500 | 0.425317 | 0.623665 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.537478 | 1.123672 | 1.941365 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.565397 | 1.243036 | 2.363012 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.549993 | 1.199738 | 1.962500 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.575946 | 1.234404 | 2.369840 | — | — | — |
| posix_descriptor_base.test | LINK | 0.222936 | 0.433035 | 0.626398 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.225136 | 0.445976 | 0.632001 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.018748 | 5.079406 | 5.241006 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.055260 | 5.155228 | 5.563320 | — | — | — |
| prepend.test | RUN | 0.829317 | 4.186870 | 4.369104 | 0.001902 | 0.002507 | 0.002169 |
| prepend_select.test | RUN | 0.820166 | 4.268658 | 4.357055 | 0.002026 | 0.002050 | 0.001973 |
| random_access_file.test | LINK | 0.483131 | 1.059622 | 1.498636 | — | — | — |
| random_access_file_select.test | LINK | 0.513648 | 1.126598 | 2.081786 | — | — | — |
| read.test | RUN | 3.828124 | 25.625003 | 24.014621 | 0.002856 | 0.002782 | 0.003021 |
| read_select.test | RUN | 3.860906 | 25.665587 | 24.137073 | 0.002959 | 0.002756 | 0.002575 |
| read_at.test | RUN | 3.834035 | 35.450797 | 31.855848 | 0.003489 | 0.003664 | 0.003373 |
| read_at_select.test | RUN | 3.874463 | 35.340165 | 32.590971 | 0.003708 | 0.003397 | 0.003493 |
| read_until.test | RUN | 1.698745 | 9.861414 | 8.540078 | 0.002313 | 0.002337 | 0.002382 |
| read_until_select.test | RUN | 1.722236 | 9.854115 | 8.996300 | 0.002326 | 0.002310 | 0.002336 |
| readable_pipe.test | LINK | 0.844793 | 4.231617 | 4.038826 | — | — | — |
| readable_pipe_select.test | LINK | 0.883344 | 4.466760 | 4.543442 | — | — | — |
| recycling_allocator.test | RUN | 0.266200 | 0.667417 | 0.933147 | 0.002118 | 0.002162 | 0.002037 |
| recycling_allocator_select.test | RUN | 0.272286 | 0.667314 | 0.930085 | 0.002150 | 0.002016 | 0.002102 |
| redirect_disposition.test | LINK | 1.155117 | 5.995701 | 6.619082 | — | — | — |
| redirect_disposition_select.test | LINK | 1.153226 | 5.945470 | 6.546016 | — | — | — |
| redirect_error.test | LINK | 1.054728 | 4.925482 | 5.647660 | — | — | — |
| redirect_error_select.test | LINK | 1.063633 | 4.928688 | 5.756453 | — | — | — |
| registered_buffer.test | LINK | 0.267868 | 0.562527 | 0.830378 | — | — | — |
| registered_buffer_select.test | LINK | 0.265266 | 0.554346 | 0.854948 | — | — | — |
| signal_set.test | RUN | 0.813956 | 4.151154 | 3.855519 | 0.002050 | 0.002314 | 0.002092 |
| signal_set_select.test | RUN | 0.822438 | 4.260633 | 4.334100 | 0.002084 | 0.002188 | 0.002099 |
| signal_set_base.test | LINK | 0.225778 | 0.420151 | 0.628838 | — | — | — |
| signal_set_base_select.test | LINK | 0.233853 | 0.435134 | 0.630126 | — | — | — |
| socket_base.test | RUN | 1.124244 | 6.339681 | 6.221790 | 0.002300 | 0.002330 | 0.002132 |
| socket_base_select.test | RUN | 1.135352 | 6.166740 | 6.247282 | 0.002240 | 0.001951 | 0.001876 |
| spawn.test | RUN | 1.736737 | 9.797778 | 9.795849 | 0.002318 | 0.002540 | 0.002248 |
| spawn_select.test | RUN | 1.757596 | 9.814262 | 9.656089 | 0.002552 | 0.002586 | 0.002648 |
| static_thread_pool.test | RUN | 0.475277 | 1.028263 | 1.516492 | 0.001739 | 0.002150 | 0.002084 |
| static_thread_pool_select.test | RUN | 0.499648 | 1.093290 | 1.998210 | 0.001941 | 0.002038 | 0.002059 |
| steady_timer.test | LINK | 0.533251 | 1.125730 | 2.115809 | — | — | — |
| steady_timer_select.test | LINK | 0.554157 | 1.174307 | 2.154849 | — | — | — |
| strand.test | RUN | 1.111981 | 5.612367 | 6.275324 | 0.002718 | 0.002947 | 0.003196 |
| strand_select.test | RUN | 1.151797 | 5.604427 | 6.137620 | 0.002838 | 0.003190 | 0.002476 |
| stream_file.test | LINK | 0.535761 | 1.080415 | 1.496304 | — | — | — |
| stream_file_select.test | LINK | 0.525177 | 1.130049 | 1.980159 | — | — | — |
| streambuf.test | RUN | 0.259715 | 0.865978 | 1.065564 | 0.001426 | 0.002022 | 0.002085 |
| streambuf_select.test | RUN | 0.199116 | 0.785853 | 1.054821 | 0.001421 | 0.001549 | 0.001826 |
| system_timer.test | LINK | 0.656708 | 3.652921 | 4.331540 | — | — | — |
| system_timer_select.test | LINK | 0.666838 | 3.420073 | 3.856757 | — | — | — |
| system_context.test | LINK | 0.289856 | 0.654104 | 0.867268 | — | — | — |
| system_context_select.test | LINK | 0.307644 | 0.697436 | 1.106741 | — | — | — |
| system_executor.test | LINK | 0.402203 | 1.993078 | 1.618909 | — | — | — |
| system_executor_select.test | LINK | 0.407289 | 1.938601 | 1.819962 | — | — | — |
| this_coro.test | LINK | 0.118553 | 0.249252 | 0.342041 | — | — | — |
| this_coro_select.test | LINK | 0.118378 | 0.247209 | 0.347246 | — | — | — |
| thread_pool.test | RUN | 0.458025 | 3.360771 | 2.193361 | 0.003501 | 0.003579 | 0.003705 |
| thread_pool_select.test | RUN | 0.477351 | 3.592553 | 2.695797 | 0.003148 | 0.003935 | 0.003117 |
| time_traits.test | LINK | 0.253803 | 0.802740 | 1.266190 | — | — | — |
| time_traits_select.test | LINK | 0.253101 | 0.812636 | 1.232647 | — | — | — |
| ts_buffer.test | LINK | 0.247342 | 0.907913 | 1.230642 | — | — | — |
| ts_buffer_select.test | LINK | 0.247956 | 0.918363 | 1.268197 | — | — | — |
| ts_executor.test | LINK | 0.345659 | 1.251887 | 1.988971 | — | — | — |
| ts_executor_select.test | LINK | 0.360558 | 1.337121 | 2.469581 | — | — | — |
| ts_internet.test | LINK | 0.378748 | 1.344263 | 2.574059 | — | — | — |
| ts_internet_select.test | LINK | 0.385127 | 1.431625 | 2.675411 | — | — | — |
| ts_io_context.test | LINK | 0.305405 | 1.047955 | 1.512074 | — | — | — |
| ts_io_context_select.test | LINK | 0.320897 | 1.130236 | 2.051838 | — | — | — |
| ts_net.test | LINK | 0.449170 | 1.682245 | 3.174641 | — | — | — |
| ts_net_select.test | LINK | 0.461711 | 1.672855 | 3.173486 | — | — | — |
| ts_netfwd.test | LINK | 0.450560 | 1.651298 | 3.159533 | — | — | — |
| ts_netfwd_select.test | LINK | 0.457510 | 1.717498 | 3.248956 | — | — | — |
| ts_socket.test | LINK | 0.369063 | 1.313038 | 2.468596 | — | — | — |
| ts_socket_select.test | LINK | 0.375960 | 1.353294 | 2.523856 | — | — | — |
| ts_timer.test | LINK | 0.321987 | 1.176373 | 2.060452 | — | — | — |
| ts_timer_select.test | LINK | 0.333460 | 1.188355 | 2.146362 | — | — | — |
| use_awaitable.test | LINK | 0.117046 | 0.415980 | 0.550057 | — | — | — |
| use_awaitable_select.test | LINK | 0.159102 | 0.401014 | 0.603096 | — | — | — |
| wait_traits.test | LINK | 0.136181 | 0.390330 | 0.530510 | — | — | — |
| wait_traits_select.test | LINK | 0.183729 | 0.412905 | 0.547329 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.176991 | 0.389496 | 0.548146 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.185456 | 0.390065 | 0.593531 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.187439 | 0.398392 | 0.605612 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.194848 | 0.410635 | 0.551063 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.185028 | 0.388584 | 0.592449 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.185956 | 0.390746 | 0.604868 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.186026 | 0.401047 | 0.552686 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.188057 | 0.409417 | 0.572373 | — | — | — |
| windows_object_handle.test | LINK | 0.495013 | 1.074006 | 1.515759 | — | — | — |
| windows_object_handle_select.test | LINK | 0.512577 | 1.118971 | 2.065888 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.507961 | 1.155212 | 1.597264 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.538743 | 1.209249 | 2.215488 | — | — | — |
| windows_random_access_handle.test | LINK | 0.503456 | 1.064945 | 1.490862 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.528180 | 1.129868 | 2.015246 | — | — | — |
| windows_stream_handle.test | LINK | 0.500204 | 1.084513 | 1.536091 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.540949 | 1.154932 | 2.036174 | — | — | — |
| writable_pipe.test | LINK | 0.866867 | 4.360228 | 4.380611 | — | — | — |
| writable_pipe_select.test | LINK | 0.889919 | 4.546505 | 4.756038 | — | — | — |
| write.test | RUN | 3.749104 | 21.496494 | 23.545351 | 0.003088 | 0.002786 | 0.002646 |
| write_select.test | RUN | 3.767839 | 21.617860 | 24.037712 | 0.003052 | 0.002974 | 0.002648 |
| write_at.test | RUN | 3.819960 | 30.200913 | 30.854722 | 0.003099 | 0.003221 | 0.003131 |
| write_at_select.test | RUN | 3.869156 | 30.482861 | 30.396471 | 0.003138 | 0.003358 | 0.003109 |
| any_executor.test | RUN | 1.267364 | 10.279004 | 8.805570 | 0.002716 | 0.002902 | 0.002662 |
| blocking.test | RUN | 2.780872 | 12.280825 | 19.794048 | 0.008510 | 0.007557 | 0.008886 |
| blocking_adaptation.test | RUN | 1.428269 | 5.414239 | 9.133012 | 0.004678 | 0.004430 | 0.004838 |
| context_as.test | RUN | 0.687299 | 3.840699 | 3.005580 | 0.002118 | 0.002062 | 0.002128 |
| executor.test | RUN | 0.204461 | 0.413918 | 0.607040 | 0.001971 | 0.002175 | 0.002033 |
| inline_exception_handling.test | RUN | 2.529815 | 11.868007 | 18.351807 | 0.005637 | 0.005654 | 0.005740 |
| invocable_archetype.test | RUN | 0.199201 | 0.415996 | 0.575376 | 0.002033 | 0.002134 | 0.001998 |
| mapping.test | RUN | 2.545299 | 11.270553 | 19.144998 | 0.005721 | 0.006076 | 0.005941 |
| outstanding_work.test | RUN | 1.315596 | 5.185762 | 8.919547 | 0.004696 | 0.004210 | 0.004690 |
| prefer_only.test | RUN | 0.432438 | 2.178820 | 2.040388 | 0.002209 | 0.001880 | 0.001966 |
| relationship.test | RUN | 1.051826 | 5.093604 | 8.186857 | 0.003221 | 0.004600 | 0.003190 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.013× | 1.010×, 1.016× | 0.987× |
| clang | 1.000× | 1.002×, 0.997× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 4 | 0.001948s | 0.001907s | 0.001938s | byte equality observed |
| any_completion_executor_select.test | 2 | 0.001911s | 0.001950s | 0.001899s | byte equality observed |
| any_completion_handler.test | 8 | 0.001516s | 0.001510s | 0.001511s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001502s | 0.001507s | 0.001498s | byte equality observed |
| any_io_executor.test | 4 | 0.001891s | 0.001907s | 0.001892s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001906s | 0.001936s | 0.001876s | byte equality observed |
| append.test | 7 | 0.001427s | 0.001419s | 0.001492s | byte equality observed |
| append_select.test | 8 | 0.001400s | 0.001395s | 0.001445s | byte equality observed |
| as_tuple.test | 7 | 0.001544s | 0.001508s | 0.001530s | byte equality observed |
| as_tuple_select.test | 7 | 0.001454s | 0.001431s | 0.001429s | byte equality observed |
| bind_allocator.test | 1 | 0.001828s | 0.001791s | 0.001781s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001639s | 0.001621s | 0.001519s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001339s | 0.001319s | 0.001334s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001223s | 0.001216s | 0.001213s | byte equality observed |
| bind_executor.test | 1 | 0.001809s | 0.001806s | 0.001803s | byte equality observed |
| bind_executor_select.test | 1 | 0.002070s | 0.002011s | 0.002019s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001271s | 0.001272s | 0.001279s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001323s | 0.001262s | 0.001286s | byte equality observed |
| buffer.test | 10 | 0.001273s | 0.001304s | 0.001259s | byte equality observed |
| buffer_select.test | 10 | 0.001230s | 0.001232s | 0.001196s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001599s | 0.001595s | 0.001602s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001578s | 0.001551s | 0.001618s | byte equality observed |
| buffered_stream.test | 10 | 0.001602s | 0.001627s | 0.001571s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001580s | 0.001542s | 0.001647s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001580s | 0.001538s | 0.001602s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001583s | 0.001539s | 0.001567s | byte equality observed |
| buffers_iterator.test | 10 | 0.001209s | 0.001193s | 0.001193s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001161s | 0.001205s | 0.001189s | byte equality observed |
| cancel_after.test | 1 | 0.003094s | 0.003299s | 0.003261s | byte equality observed |
| cancel_after_select.test | 1 | 0.002672s | 0.002815s | 0.002700s | byte equality observed |
| cancel_at.test | 1 | 0.003304s | 0.003504s | 0.003433s | byte equality observed |
| cancel_at_select.test | 1 | 0.003190s | 0.003387s | 0.003217s | byte equality observed |
| co_composed.test | 10 | 0.001206s | 0.001215s | 0.001227s | byte equality observed |
| co_composed_select.test | 10 | 0.001175s | 0.001201s | 0.001145s | byte equality observed |
| compose.test | 1 | 0.001783s | 0.001892s | 0.001882s | byte equality observed |
| compose_select.test | 1 | 0.001524s | 0.001528s | 0.001520s | byte equality observed |
| composed.test | 1 | 0.002028s | 0.002085s | 0.002071s | byte equality observed |
| composed_select.test | 1 | 0.001577s | 0.001616s | 0.001599s | byte equality observed |
| config.test | 10 | 0.001267s | 0.001294s | 0.001309s | byte equality observed |
| config_select.test | 10 | 0.001320s | 0.001336s | 0.001292s | byte equality observed |
| connect_pipe.test | 10 | 0.001308s | 0.001388s | 0.001354s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001322s | 0.001363s | 0.001314s | byte equality observed |
| consign.test | 10 | 0.001336s | 0.001279s | 0.001317s | byte equality observed |
| consign_select.test | 10 | 0.001250s | 0.001262s | 0.001203s | byte equality observed |
| deadline_timer.test | 1 | 0.002584s | 0.002612s | 0.002572s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002331s | 0.002337s | 0.002303s | byte equality observed |
| deferred.test | 10 | 0.001129s | 0.001133s | 0.001133s | byte equality observed |
| deferred_select.test | 10 | 0.001078s | 0.001083s | 0.001079s | byte equality observed |
| disposition.test | 10 | 0.001140s | 0.001145s | 0.001143s | byte equality observed |
| disposition_select.test | 10 | 0.001132s | 0.001138s | 0.001139s | byte equality observed |
| error.test | 10 | 0.001128s | 0.001131s | 0.001123s | byte equality observed |
| error_select.test | 10 | 0.001132s | 0.001133s | 0.001118s | byte equality observed |
| inline_executor.test | 10 | 0.001137s | 0.001143s | 0.001124s | byte equality observed |
| inline_executor_select.test | 10 | 0.001140s | 0.001142s | 0.001123s | byte equality observed |
| inline_or_executor.test | 10 | 0.001143s | 0.001150s | 0.001120s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001146s | 0.001147s | 0.001110s | byte equality observed |
| io_context.test | 1 | 0.002112s | 0.002048s | 0.002077s | byte equality observed |
| io_context_select.test | 1 | 0.002340s | 0.002407s | 0.002439s | byte equality observed |
| io_context_strand.test | 1 | 0.002418s | 0.002420s | 0.002384s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002123s | 0.002166s | 0.002148s | byte equality observed |
| ip_host_name.test | 10 | 0.001147s | 0.001149s | 0.001145s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001090s | 0.001118s | 0.001096s | byte equality observed |
| ip_icmp.test | 10 | 0.001137s | 0.001158s | 0.001123s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001128s | 0.001157s | 0.001122s | byte equality observed |
| ip_multicast.test | 10 | 0.001230s | 0.001234s | 0.001220s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001209s | 0.001212s | 0.001195s | byte equality observed |
| ip_tcp.test | 10 | 0.001720s | 0.001723s | 0.001714s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001634s | 0.001630s | 0.001641s | byte equality observed |
| ip_udp.test | 10 | 0.001227s | 0.001289s | 0.001242s | byte equality observed |
| ip_udp_select.test | 10 | 0.001223s | 0.001329s | 0.001223s | byte equality observed |
| ip_unicast.test | 10 | 0.001193s | 0.001294s | 0.001192s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001174s | 0.001306s | 0.001170s | byte equality observed |
| ip_v6_only.test | 10 | 0.001188s | 0.001339s | 0.001194s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001287s | 0.001314s | 0.001171s | byte equality observed |
| is_read_buffered.test | 10 | 0.001257s | 0.001189s | 0.001118s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001225s | 0.001319s | 0.001158s | byte equality observed |
| is_write_buffered.test | 10 | 0.001196s | 0.001233s | 0.001214s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001232s | 0.001282s | 0.001240s | byte equality observed |
| prepend.test | 10 | 0.001307s | 0.001302s | 0.001283s | byte equality observed |
| prepend_select.test | 10 | 0.001247s | 0.001263s | 0.001233s | byte equality observed |
| read.test | 10 | 0.001716s | 0.001697s | 0.001690s | byte equality observed |
| read_at.test | 9 | 0.002076s | 0.002213s | 0.002096s | byte equality observed |
| read_at_select.test | 9 | 0.002067s | 0.002176s | 0.002181s | byte equality observed |
| read_select.test | 10 | 0.001732s | 0.001713s | 0.001688s | byte equality observed |
| read_until.test | 10 | 0.001429s | 0.001423s | 0.001408s | byte equality observed |
| read_until_select.test | 10 | 0.001449s | 0.001390s | 0.001459s | byte equality observed |
| recycling_allocator.test | 10 | 0.001242s | 0.001237s | 0.001183s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001201s | 0.001223s | 0.001176s | byte equality observed |
| signal_set.test | 10 | 0.001235s | 0.001260s | 0.001260s | byte equality observed |
| signal_set_select.test | 10 | 0.001209s | 0.001225s | 0.001189s | byte equality observed |
| socket_base.test | 10 | 0.001350s | 0.001393s | 0.001318s | byte equality observed |
| socket_base_select.test | 10 | 0.001325s | 0.001371s | 0.001302s | byte equality observed |
| spawn.test | 10 | 0.001467s | 0.001458s | 0.001526s | byte equality observed |
| spawn_select.test | 10 | 0.001446s | 0.001496s | 0.001456s | byte equality observed |
| static_thread_pool.test | 10 | 0.001236s | 0.001202s | 0.001192s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001160s | 0.001171s | 0.001150s | byte equality observed |
| strand.test | 1 | 0.002187s | 0.002210s | 0.002228s | byte equality observed |
| strand_select.test | 1 | 0.001815s | 0.001907s | 0.001791s | byte equality observed |
| streambuf.test | 10 | 0.001227s | 0.001198s | 0.001239s | byte equality observed |
| streambuf_select.test | 10 | 0.001215s | 0.001237s | 0.001262s | byte equality observed |
| thread_pool.test | 8 | 0.002878s | 0.002868s | 0.002887s | byte equality observed |
| thread_pool_select.test | 7 | 0.002844s | 0.002815s | 0.002833s | byte equality observed |
| write.test | 10 | 0.001779s | 0.001813s | 0.001771s | byte equality observed |
| write_at.test | 10 | 0.001888s | 0.001952s | 0.001846s | byte equality observed |
| write_at_select.test | 10 | 0.001936s | 0.001957s | 0.001888s | byte equality observed |
| write_select.test | 10 | 0.001787s | 0.001764s | 0.001694s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
